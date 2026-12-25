use crate::api::AppState;
use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::Json;
use bytes::Bytes;
use chrono::{DateTime, Local};
use futures_core::Stream;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, SeekFrom};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub size_format: String,
    pub modified: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileListResponse {
    pub path: String,
    pub parent: Option<String>,
    pub root: String,
    pub entries: Vec<FileEntry>,
}

#[derive(Deserialize)]
pub struct MkdirReq {
    pub path: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct RenameReq {
    pub path: String,
    pub new_name: String,
}

struct MpscBytesStream {
    rx: mpsc::Receiver<Result<Bytes, std::io::Error>>,
}

impl Stream for MpscBytesStream {
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx)
    }
}

fn json_resp(status: StatusCode, body: String) -> Response {
    let mut resp = (status, body).into_response();
    let h = resp.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store, no-cache, must-revalidate, max-age=0"),
    );
    resp
}

pub fn normalize_rel_path(raw: &str) -> String {
    let cleaned = raw.replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in cleaned.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        "/".into()
    } else {
        format!("/{}", parts.join("/"))
    }
}

pub fn is_valid_filename(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty()
        && trimmed != "."
        && trimmed != ".."
        && !trimmed.contains('/')
        && !trimmed.contains('\\')
        && !trimmed.contains('\0')
        && trimmed.len() <= 255
}

pub fn resolve_jailed_existing(root: &Path, rel: &str) -> Result<(PathBuf, String), &'static str> {
    let canon_root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let norm = normalize_rel_path(rel);
    let mut candidate = canon_root.clone();
    for seg in norm.trim_start_matches('/').split('/').filter(|s| !s.is_empty()) {
        if seg == ".." || seg == "." {
            return Err("非法路径");
        }
        candidate.push(seg);
    }

    let canon_target = fs::canonicalize(&candidate).map_err(|_| "路径不存在")?;
    if !canon_target.starts_with(&canon_root) {
        return Err("禁止越权访问存储根目录之外的路径");
    }
    Ok((canon_target, norm))
}

pub fn resolve_jailed_child(
    root: &Path,
    parent_rel: &str,
    child_name: &str,
) -> Result<(PathBuf, String), &'static str> {
    if !is_valid_filename(child_name) {
        return Err("文件名包含非法字符");
    }
    let (parent_dir, parent_norm) = resolve_jailed_existing(root, parent_rel)?;
    if !parent_dir.is_dir() {
        return Err("目标父路径不是目录");
    }
    let child = parent_dir.join(child_name.trim());
    let mut comps = Path::new(child_name.trim()).components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => return Err("非法文件名"),
    }
    let child_rel = if parent_norm == "/" {
        format!("/{}", child_name.trim())
    } else {
        format!("{parent_norm}/{}", child_name.trim())
    };
    Ok((child, child_rel))
}

/// Parses a single RFC 9110 byte range header (`bytes=start-end`, `bytes=start-`, `bytes=-suffix`).
/// Returns `Ok(Some((start, end_inclusive)))`, `Ok(None)` if not a byte range, or `Err(())` if unsatisfiable.
pub fn parse_byte_range(header_val: &str, file_len: u64) -> Result<Option<(u64, u64)>, ()> {
    let Some(spec) = header_val.trim().strip_prefix("bytes=") else {
        return Ok(None);
    };
    // Only handle first range if multi-range is requested
    let first = spec.split(',').next().unwrap_or("").trim();
    let Some((start_s, end_s)) = first.split_once('-') else {
        return Err(());
    };
    if file_len == 0 {
        return Err(());
    }

    if start_s.is_empty() {
        // Suffix range: bytes=-N
        let suffix: u64 = end_s.parse().map_err(|_| ())?;
        if suffix == 0 {
            return Err(());
        }
        let start = file_len.saturating_sub(suffix);
        Ok(Some((start, file_len - 1)))
    } else {
        let start: u64 = start_s.parse().map_err(|_| ())?;
        if start >= file_len {
            return Err(());
        }
        let end = if end_s.is_empty() {
            file_len - 1
        } else {
            let parsed_end: u64 = end_s.parse().map_err(|_| ())?;
            if parsed_end < start {
                return Err(());
            }
            parsed_end.min(file_len - 1)
        };
        Ok(Some((start, end)))
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn guess_mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("txt" | "log" | "md" | "conf" | "ini" | "sh" | "rs" | "js" | "css" | "yml" | "yaml" | "toml") => {
            "text/plain; charset=utf-8"
        }
        Some("json") => "application/json; charset=utf-8",
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("mp4" | "m4v" | "mov") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mp3") => "audio/mpeg",
        Some("m4a") => "audio/mp4",
        Some("ogg") => "audio/ogg",
        Some("flac") => "audio/flac",
        Some("wav") => "audio/wav",
        Some("pdf") => "application/pdf",
        Some("zip") => "application/zip",
        _ => "application/octet-stream",
    }
}

fn percent_encode_filename(name: &str) -> String {
    let mut out = String::with_capacity(name.len() * 2);
    for &b in name.as_bytes() {
        let safe = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if safe {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub async fn api_files_list(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let rel = params.get("path").map(|s| s.as_str()).unwrap_or("/");
    let (target, norm) = match resolve_jailed_existing(&state.storage_root, rel) {
        Ok(v) => v,
        Err(msg) => {
            return json_resp(
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": msg}).to_string(),
            );
        }
    };

    if !target.is_dir() {
        return json_resp(
            StatusCode::BAD_REQUEST,
            r#"{"error":"目标不是目录"}"#.into(),
        );
    }

    let mut rd = match tokio::fs::read_dir(&target).await {
        Ok(r) => r,
        Err(e) => {
            return json_resp(
                StatusCode::FORBIDDEN,
                serde_json::json!({"error": format!("无法读取目录: {e}")}).to_string(),
            );
        }
    };

    let mut entries = Vec::new();
    while let Ok(Some(entry)) = rd.next_entry().await {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(".pnas_upload_") {
            continue;
        }
        let Ok(meta) = entry.metadata().await else {
            continue;
        };
        let is_dir = meta.is_dir();
        let size = if is_dir { 0 } else { meta.len() };
        let modified = meta
            .modified()
            .ok()
            .map(|t| {
                let dt: DateTime<Local> = t.into();
                dt.format("%Y-%m-%d %H:%M").to_string()
            })
            .unwrap_or_else(|| "--".into());
        let entry_path = if norm == "/" {
            format!("/{name}")
        } else {
            format!("{norm}/{name}")
        };

        entries.push(FileEntry {
            name,
            path: entry_path,
            is_dir,
            size,
            size_format: if is_dir { "--".into() } else { format_bytes(size) },
            modified,
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let parent = if norm == "/" {
        None
    } else {
        let trimmed = norm.trim_end_matches('/');
        match trimmed.rfind('/') {
            Some(0) | None => Some("/".into()),
            Some(idx) => Some(trimmed[..idx].to_string()),
        }
    };

    let payload = FileListResponse {
        path: norm,
        parent,
        root: state.storage_root.to_string_lossy().to_string(),
        entries,
    };

    json_resp(
        StatusCode::OK,
        serde_json::to_string(&payload).unwrap_or_default(),
    )
}

pub async fn api_files_download(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let rel = params.get("path").map(|s| s.as_str()).unwrap_or("");
    let inline = params.get("inline").map(|s| s == "1").unwrap_or(false);

    let (target, _) = match resolve_jailed_existing(&state.storage_root, rel) {
        Ok(v) => v,
        Err(msg) => {
            return json_resp(
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": msg}).to_string(),
            );
        }
    };

    if !target.is_file() {
        return json_resp(StatusCode::NOT_FOUND, r#"{"error":"文件不存在"}"#.into());
    }

    let meta = match tokio::fs::metadata(&target).await {
        Ok(m) => m,
        Err(e) => {
            return json_resp(
                StatusCode::INTERNAL_SERVER_ERROR,
                serde_json::json!({"error": e.to_string()}).to_string(),
            );
        }
    };
    let file_len = meta.len();

    // Parse optional HTTP Range header for video/audio scrubbing (206 Partial Content)
    let range_req = match headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        Some(raw) => match parse_byte_range(raw, file_len) {
            Ok(opt) => opt,
            Err(()) => {
                let mut resp = (StatusCode::RANGE_NOT_SATISFIABLE, "Range Not Satisfiable")
                    .into_response();
                if let Ok(v) = HeaderValue::from_str(&format!("bytes */{file_len}")) {
                    resp.headers_mut().insert(header::CONTENT_RANGE, v);
                }
                return resp;
            }
        },
        None => None,
    };

    let (start, to_send, status_code) = match range_req {
        Some((s, e)) => (s, e - s + 1, StatusCode::PARTIAL_CONTENT),
        None => (0, file_len, StatusCode::OK),
    };

    let mut file = match tokio::fs::File::open(&target).await {
        Ok(f) => f,
        Err(e) => {
            return json_resp(
                StatusCode::FORBIDDEN,
                serde_json::json!({"error": format!("打开文件失败: {e}")}).to_string(),
            );
        }
    };

    if start > 0 && file.seek(SeekFrom::Start(start)).await.is_err() {
        return json_resp(
            StatusCode::INTERNAL_SERVER_ERROR,
            r#"{"error":"文件定位失败"}"#.into(),
        );
    }

    let (tx, rx) = mpsc::channel::<Result<Bytes, std::io::Error>>(4);
    tokio::spawn(async move {
        let mut remaining = to_send;
        let mut buf = vec![0u8; 64 * 1024];
        while remaining > 0 {
            let chunk_cap = (buf.len() as u64).min(remaining) as usize;
            match file.read(&mut buf[..chunk_cap]).await {
                Ok(0) => break,
                Ok(n) => {
                    remaining = remaining.saturating_sub(n as u64);
                    if tx.send(Ok(Bytes::copy_from_slice(&buf[..n]))).await.is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let _ = tx.send(Err(e)).await;
                    break;
                }
            }
        }
    });

    let filename = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("download");
    let encoded = percent_encode_filename(filename);
    let disp_kind = if inline { "inline" } else { "attachment" };
    let disposition = format!("{disp_kind}; filename*=UTF-8''{encoded}");

    let mut resp = Response::new(Body::from_stream(MpscBytesStream { rx }));
    *resp.status_mut() = status_code;
    let h = resp.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(guess_mime(&target)));
    h.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if let Ok(v) = HeaderValue::from_str(&to_send.to_string()) {
        h.insert(header::CONTENT_LENGTH, v);
    }
    if let Some((s, e)) = range_req
        && let Ok(v) = HeaderValue::from_str(&format!("bytes {s}-{e}/{file_len}"))
    {
        h.insert(header::CONTENT_RANGE, v);
    }
    if let Ok(v) = HeaderValue::from_str(&disposition) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    resp
}

pub async fn api_files_upload(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
    body: Body,
) -> Response {
    let dir_rel = params.get("path").map(|s| s.as_str()).unwrap_or("/");
    let name = params.get("name").map(|s| s.as_str()).unwrap_or("");

    let (final_path, final_rel) = match resolve_jailed_child(&state.storage_root, dir_rel, name) {
        Ok(v) => v,
        Err(msg) => {
            return json_resp(
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": msg}).to_string(),
            );
        }
    };

    let parent_dir = final_path.parent().unwrap_or(&state.storage_root);
    let tmp_name = format!(
        ".pnas_upload_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let tmp_path = parent_dir.join(tmp_name);

    let mut file = match tokio::fs::File::create(&tmp_path).await {
        Ok(f) => f,
        Err(e) => {
            return json_resp(
                StatusCode::INTERNAL_SERVER_ERROR,
                serde_json::json!({"error": format!("创建文件失败: {e}")}).to_string(),
            );
        }
    };

    let mut written: u64 = 0;
    let mut stream = body.into_data_stream();
    while let Some(chunk_res) =
        std::future::poll_fn(|cx| Pin::new(&mut stream).poll_next(cx)).await
    {
        match chunk_res {
            Ok(bytes) => {
                if let Err(e) = file.write_all(&bytes).await {
                    let _ = tokio::fs::remove_file(&tmp_path).await;
                    return json_resp(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        serde_json::json!({"error": format!("写入失败: {e}")}).to_string(),
                    );
                }
                written = written.saturating_add(bytes.len() as u64);
            }
            Err(e) => {
                let _ = tokio::fs::remove_file(&tmp_path).await;
                return json_resp(
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({"error": format!("接收数据中断: {e}")}).to_string(),
                );
            }
        }
    }

    if let Err(e) = file.flush().await {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return json_resp(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": format!("落盘失败: {e}")}).to_string(),
        );
    }
    drop(file);

    if let Err(e) = tokio::fs::rename(&tmp_path, &final_path).await {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return json_resp(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": format!("保存文件失败: {e}")}).to_string(),
        );
    }

    json_resp(
        StatusCode::OK,
        serde_json::json!({
            "status": "ok",
            "path": final_rel,
            "bytes": written,
            "size_format": format_bytes(written)
        })
        .to_string(),
    )
}

pub async fn api_files_mkdir(
    State(state): State<Arc<AppState>>,
    Json(req): Json<MkdirReq>,
) -> Response {
    let (target, rel) = match resolve_jailed_child(&state.storage_root, &req.path, &req.name) {
        Ok(v) => v,
        Err(msg) => {
            return json_resp(
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": msg}).to_string(),
            );
        }
    };

    match tokio::fs::create_dir(&target).await {
        Ok(()) => json_resp(
            StatusCode::OK,
            serde_json::json!({"status": "ok", "path": rel}).to_string(),
        ),
        Err(e) => json_resp(
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error": format!("创建目录失败: {e}")}).to_string(),
        ),
    }
}

pub async fn api_files_rename(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RenameReq>,
) -> Response {
    let (src_path, src_norm) = match resolve_jailed_existing(&state.storage_root, &req.path) {
        Ok(v) => v,
        Err(msg) => {
            return json_resp(
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": msg}).to_string(),
            );
        }
    };
    if src_norm == "/" {
        return json_resp(
            StatusCode::BAD_REQUEST,
            r#"{"error":"禁止重命名存储根目录"}"#.into(),
        );
    }

    let parent_rel = match src_norm.trim_end_matches('/').rfind('/') {
        Some(0) | None => "/",
        Some(idx) => &src_norm[..idx],
    };

    let (dst_path, dst_rel) =
        match resolve_jailed_child(&state.storage_root, parent_rel, &req.new_name) {
            Ok(v) => v,
            Err(msg) => {
                return json_resp(
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({"error": msg}).to_string(),
                );
            }
        };

    if dst_path == src_path {
        return json_resp(
            StatusCode::OK,
            serde_json::json!({"status": "ok", "path": dst_rel}).to_string(),
        );
    }
    if dst_path.exists() {
        return json_resp(
            StatusCode::CONFLICT,
            r#"{"error":"目标名称已存在，请换一个名称"}"#.into(),
        );
    }

    match tokio::fs::rename(&src_path, &dst_path).await {
        Ok(()) => json_resp(
            StatusCode::OK,
            serde_json::json!({"status": "ok", "path": dst_rel}).to_string(),
        ),
        Err(e) => json_resp(
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error": format!("重命名失败: {e}")}).to_string(),
        ),
    }
}

pub async fn api_files_delete(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let rel = params.get("path").map(|s| s.as_str()).unwrap_or("");
    let (target, norm) = match resolve_jailed_existing(&state.storage_root, rel) {
        Ok(v) => v,
        Err(msg) => {
            return json_resp(
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": msg}).to_string(),
            );
        }
    };

    if norm == "/" {
        return json_resp(
            StatusCode::BAD_REQUEST,
            r#"{"error":"禁止删除存储根目录"}"#.into(),
        );
    }

    let res = if target.is_dir() {
        tokio::fs::remove_dir(&target).await
    } else {
        tokio::fs::remove_file(&target).await
    };

    match res {
        Ok(()) => json_resp(StatusCode::OK, r#"{"status":"ok"}"#.into()),
        Err(e) => json_resp(
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error": format!("删除失败 (仅支持删除单个文件或空目录): {e}")})
                .to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_and_filename_validation() {
        assert_eq!(normalize_rel_path(""), "/");
        assert_eq!(normalize_rel_path("/a/b/../c/"), "/a/c");
        assert_eq!(normalize_rel_path("../../../../etc/passwd"), "/etc/passwd");
        assert!(is_valid_filename("report 2026.pdf"));
        assert!(!is_valid_filename(".."));
        assert!(!is_valid_filename("a/b"));
        assert!(!is_valid_filename(""));
    }

    #[test]
    fn jail_blocks_symlink_and_escape() {
        let tmp = std::env::temp_dir().join(format!("pnas_files_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("sub")).unwrap();
        fs::write(tmp.join("sub/hello.txt"), b"hi").unwrap();

        let (resolved, norm) = resolve_jailed_existing(&tmp, "/sub/hello.txt").unwrap();
        assert_eq!(norm, "/sub/hello.txt");
        assert!(resolved.ends_with("sub/hello.txt"));

        assert!(resolve_jailed_existing(&tmp, "/../../../etc/passwd").is_err());

        let (child, child_rel) = resolve_jailed_child(&tmp, "/sub", "new.bin").unwrap();
        assert_eq!(child_rel, "/sub/new.bin");
        assert!(child.ends_with("sub/new.bin"));
        assert!(resolve_jailed_child(&tmp, "/sub", "../escape").is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn http_range_parsing() {
        assert_eq!(parse_byte_range("bytes=0-9", 100), Ok(Some((0, 9))));
        assert_eq!(parse_byte_range("bytes=90-500", 100), Ok(Some((90, 99))));
        assert_eq!(parse_byte_range("bytes=50-", 100), Ok(Some((50, 99))));
        assert_eq!(parse_byte_range("bytes=-10", 100), Ok(Some((90, 99))));
        assert_eq!(parse_byte_range("bytes=-500", 100), Ok(Some((0, 99))));
        assert_eq!(parse_byte_range("bytes=100-", 100), Err(()));
        assert_eq!(parse_byte_range("bytes=20-10", 100), Err(()));
        assert_eq!(parse_byte_range("bytes=-0", 100), Err(()));
        assert_eq!(parse_byte_range("items=0-5", 100), Ok(None));
    }

    #[test]
    fn format_bytes_human_readable() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(2 * 1024 * 1024), "2.00 MB");
    }
}
