use crate::charge_limit::ChargeLimiter;
use crate::config::{
    Config, ConfigBackup, FtpAuthConfig, OpenListConfig, ServicesUiConfig, UiConfig,
    normalize_charge_limit, save_config_atomic,
};
use crate::crypto;
use crate::files;
use crate::hardware::StaticHardwareInfo;
use crate::openlist::{self, OpenListManager};
use crate::services::{ServiceDefinition, ServiceMonitor};
use crate::storage::StorageScanner;
use crate::telemetry::{self, TelemetryEngine};
use axum::body::Body;
use axum::extract::{Query, Request, State};
use axum::http::{HeaderValue, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use bytes::Bytes;
use chrono::Local;
use futures_core::Stream;
use rust_embed::Embed;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{RwLock, broadcast, mpsc};

const MAX_ACTIVE_SESSIONS: usize = 64;
const LOGIN_MAX_FAILURES: u32 = 5;
const LOGIN_LOCKOUT_SECS: u64 = 30;

#[derive(Embed)]
#[folder = "../web"]
struct EmbeddedWebAssets;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClipboardData {
    pub text: String,
    pub updated_at: String,
}

#[derive(Debug, Default)]
pub struct LoginGuard {
    failed_attempts: u32,
    locked_until: Option<Instant>,
}

impl LoginGuard {
    pub fn check_locked(&mut self) -> Option<u64> {
        if let Some(until) = self.locked_until {
            let now = Instant::now();
            if now < until {
                return Some(until.duration_since(now).as_secs().max(1));
            }
            self.locked_until = None;
            self.failed_attempts = 0;
        }
        None
    }

    pub fn record_failure(&mut self) -> Option<u64> {
        self.failed_attempts = self.failed_attempts.saturating_add(1);
        if self.failed_attempts >= LOGIN_MAX_FAILURES {
            self.failed_attempts = 0;
            self.locked_until = Some(Instant::now() + Duration::from_secs(LOGIN_LOCKOUT_SECS));
            return Some(LOGIN_LOCKOUT_SECS);
        }
        None
    }

    pub fn record_success(&mut self) {
        self.failed_attempts = 0;
        self.locked_until = None;
    }
}

pub struct AppState {
    pub hardware: Arc<StaticHardwareInfo>,
    pub config: Arc<RwLock<Config>>,
    pub config_path: PathBuf,
    pub log_path: PathBuf,
    pub storage_root: PathBuf,
    pub ftp_auth_live: Arc<RwLock<FtpAuthConfig>>,
    pub ftp_auth_gen: Arc<AtomicU64>,
    pub charge_limiter: Arc<ChargeLimiter>,
    pub openlist: Arc<OpenListManager>,
    pub telemetry: Arc<TelemetryEngine>,
    pub storage: Arc<StorageScanner>,
    pub services: Arc<ServiceMonitor>,
    pub clipboard: Arc<RwLock<ClipboardData>>,
    pub auth_tokens: Arc<RwLock<VecDeque<String>>>,
    pub login_guard: Arc<RwLock<LoginGuard>>,
    pub external_web_dir: Option<PathBuf>,
    pub speedtest_busy: Arc<AtomicBool>,
}

struct SseBytesStream {
    rx: mpsc::Receiver<Result<Bytes, std::io::Error>>,
}

impl Stream for SseBytesStream {
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx)
    }
}

struct SpeedtestSlotGuard {
    flag: Arc<AtomicBool>,
}

impl Drop for SpeedtestSlotGuard {
    fn drop(&mut self) {
        self.flag.store(false, Ordering::Release);
    }
}

struct ZeroCopyChunkStream {
    remaining: usize,
    chunk: Bytes,
    _guard: SpeedtestSlotGuard,
}

impl Stream for ZeroCopyChunkStream {
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.remaining == 0 {
            return Poll::Ready(None);
        }
        let n = self.remaining.min(self.chunk.len());
        self.remaining -= n;
        Poll::Ready(Some(Ok(self.chunk.slice(0..n))))
    }
}

pub fn build_router(state: Arc<AppState>) -> Router {
    let protected_api = Router::new()
        .route("/api/status", get(api_status))
        .route("/api/events", get(api_events))
        .route("/api/hardware", get(api_hardware))
        .route("/api/storage/categories", get(api_storage_categories))
        .route("/api/storage/rescan", post(api_storage_rescan))
        .route("/api/files/list", get(files::api_files_list))
        .route("/api/files/download", get(files::api_files_download))
        .route("/api/files/upload", post(files::api_files_upload))
        .route("/api/files/mkdir", post(files::api_files_mkdir))
        .route("/api/files/rename", post(files::api_files_rename))
        .route("/api/files", delete(files::api_files_delete))
        .route(
            "/api/config",
            get(api_get_config)
                .put(api_save_config)
                .post(api_save_config),
        )
        .route("/api/config/export", get(api_export_config))
        .route("/api/config/import", post(api_import_config))
        .route("/api/settings/security", put(api_save_security_settings))
        .route(
            "/api/services",
            get(api_get_services)
                .post(api_add_service)
                .put(api_update_service)
                .delete(api_delete_service),
        )
        .route("/api/clipboard", get(api_get_clipboard).post(api_set_clipboard))
        .route("/api/openlist/status", get(api_openlist_status))
        .route("/api/openlist/start", post(api_openlist_start))
        .route("/api/openlist/stop", post(api_openlist_stop))
        .route("/api/openlist/restart", post(api_openlist_restart))
        .route("/api/openlist/install", post(api_openlist_install))
        .route("/api/openlist/password", post(api_openlist_password))
        .route("/api/openlist/config", put(api_openlist_config))
        .route(
            "/api/openlist/logs",
            get(api_openlist_logs).delete(api_clear_openlist_logs),
        )
        .route("/api/logs", get(api_get_logs).delete(api_clear_logs))
        .route("/api/system/restart", post(api_system_restart))
        .route("/api/system/reboot", post(api_system_reboot))
        .route("/api/ping", get(api_ping))
        .route("/api/speedtest/download", get(api_speedtest_download))
        .route("/api/speedtest/upload", post(api_speedtest_upload))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            auth_guard_middleware,
        ));

    Router::new()
        .route("/api/auth/status", get(api_auth_status))
        .route("/api/auth/login", post(api_auth_login))
        .route("/api/auth/logout", post(api_auth_logout))
        .merge(protected_api)
        .fallback(serve_web_asset)
        .with_state(state)
}

fn no_cache_json(status: StatusCode, body: String) -> Response {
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

fn extract_token(req: &Request) -> Option<String> {
    if let Some(val) = req
        .headers()
        .get("x-pocketnas-token")
        .and_then(|v| v.to_str().ok())
        && !val.trim().is_empty()
    {
        return Some(val.trim().to_string());
    }
    if let Some(cookie) = req
        .headers()
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
    {
        for part in cookie.split(';') {
            let trimmed = part.trim();
            if let Some(v) = trimmed.strip_prefix("pnas_token=")
                && !v.is_empty()
            {
                return Some(v.to_string());
            }
        }
    }
    None
}

async fn is_valid_session_token(state: &AppState, token: &str) -> bool {
    let tokens = state.auth_tokens.read().await;
    tokens
        .iter()
        .any(|stored| crypto::constant_time_eq(stored.as_bytes(), token.as_bytes()))
}

async fn auth_guard_middleware(
    State(state): State<Arc<AppState>>,
    req: Request,
    next: Next,
) -> Response {
    let (enabled, has_pw) = {
        let cfg = state.config.read().await;
        (cfg.web_auth.enabled, !cfg.web_auth.password.is_empty())
    };
    if !enabled || !has_pw {
        return next.run(req).await;
    }

    if let Some(token) = extract_token(&req)
        && is_valid_session_token(&state, &token).await
    {
        return next.run(req).await;
    }

    no_cache_json(
        StatusCode::UNAUTHORIZED,
        r#"{"error":"unauthorized","message":"请输入控制台访问密码"}"#.into(),
    )
}

async fn api_auth_status(State(state): State<Arc<AppState>>, req: Request) -> Response {
    let (enabled, has_pw) = {
        let cfg = state.config.read().await;
        (cfg.web_auth.enabled, !cfg.web_auth.password.is_empty())
    };
    let required = enabled && has_pw;
    let authenticated = if !required {
        true
    } else if let Some(tok) = extract_token(&req) {
        is_valid_session_token(&state, &tok).await
    } else {
        false
    };
    no_cache_json(
        StatusCode::OK,
        serde_json::json!({
            "auth_required": required,
            "authenticated": authenticated
        })
        .to_string(),
    )
}

#[derive(Deserialize)]
struct LoginReq {
    password: String,
}

async fn api_auth_login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginReq>,
) -> Response {
    if let Some(rem) = state.login_guard.write().await.check_locked() {
        return no_cache_json(
            StatusCode::TOO_MANY_REQUESTS,
            serde_json::json!({
                "error": "rate_limited",
                "message": format!("密码错误次数过多，请 {rem} 秒后重试"),
                "retry_after": rem
            })
            .to_string(),
        );
    }

    let expected = state.config.read().await.web_auth.password.clone();
    if expected.is_empty() || !crypto::verify_password(&req.password, &expected) {
        if let Some(lock_secs) = state.login_guard.write().await.record_failure() {
            return no_cache_json(
                StatusCode::TOO_MANY_REQUESTS,
                serde_json::json!({
                    "error": "rate_limited",
                    "message": format!("连续密码错误过多，已临时锁定 {lock_secs} 秒"),
                    "retry_after": lock_secs
                })
                .to_string(),
            );
        }
        return no_cache_json(
            StatusCode::UNAUTHORIZED,
            r#"{"error":"invalid_password","message":"访问密码不正确"}"#.into(),
        );
    }

    state.login_guard.write().await.record_success();

    let token = crypto::generate_session_token();
    {
        let mut tokens = state.auth_tokens.write().await;
        if tokens.len() >= MAX_ACTIVE_SESSIONS {
            tokens.pop_front();
        }
        tokens.push_back(token.clone());
    }

    let mut resp = no_cache_json(
        StatusCode::OK,
        serde_json::json!({"status": "ok", "token": token}).to_string(),
    );
    if let Ok(cookie) = HeaderValue::from_str(&format!(
        "pnas_token={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=604800"
    )) {
        resp.headers_mut().insert(header::SET_COOKIE, cookie);
    }
    resp
}

async fn api_auth_logout(State(state): State<Arc<AppState>>, req: Request) -> Response {
    if let Some(tok) = extract_token(&req) {
        state.auth_tokens.write().await.retain(|stored| stored != &tok);
    }
    let mut resp = no_cache_json(StatusCode::OK, r#"{"status":"ok"}"#.into());
    resp.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_static("pnas_token=; Path=/; HttpOnly; Max-Age=0"),
    );
    resp
}

async fn api_status(State(state): State<Arc<AppState>>) -> Response {
    let snap = state.telemetry.get_snapshot().await;
    match serde_json::to_string(&snap) {
        Ok(json) => no_cache_json(StatusCode::OK, json),
        Err(e) => no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e.to_string()}).to_string(),
        ),
    }
}

async fn api_events(State(state): State<Arc<AppState>>) -> Response {
    let (initial, mut bcast_rx, guard) = state.telemetry.subscribe_sse().await;
    let (tx, rx) = mpsc::channel::<Result<Bytes, std::io::Error>>(8);

    tokio::spawn(async move {
        let _guard = guard;
        if let Ok(json) = serde_json::to_string(&initial) {
            let frame = format!("retry: 3000\nevent: status\ndata: {json}\n\n");
            if tx.send(Ok(Bytes::from(frame))).await.is_err() {
                return;
            }
        }

        let mut keepalive = tokio::time::interval(Duration::from_secs(25));
        keepalive.tick().await;

        loop {
            tokio::select! {
                res = bcast_rx.recv() => {
                    match res {
                        Ok(snap) => {
                            if let Ok(json) = serde_json::to_string(&*snap) {
                                let frame = format!("event: status\ndata: {json}\n\n");
                                if tx.send(Ok(Bytes::from(frame))).await.is_err() {
                                    break;
                                }
                            }
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => break,
                    }
                }
                _ = keepalive.tick() => {
                    if tx.send(Ok(Bytes::from_static(b": keepalive\n\n"))).await.is_err() {
                        break;
                    }
                }
                _ = tx.closed() => break,
            }
        }
    });

    let mut resp = Response::new(Body::from_stream(SseBytesStream { rx }));
    let h = resp.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/event-stream; charset=utf-8"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store, no-cache, must-revalidate"),
    );
    h.insert(
        header::HeaderName::from_static("x-accel-buffering"),
        HeaderValue::from_static("no"),
    );
    resp
}

async fn api_hardware(State(state): State<Arc<AppState>>) -> Response {
    match serde_json::to_string(&*state.hardware) {
        Ok(json) => no_cache_json(StatusCode::OK, json),
        Err(e) => no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e.to_string()}).to_string(),
        ),
    }
}

async fn api_storage_categories(State(state): State<Arc<AppState>>) -> Response {
    let snap = state.storage.get_snapshot().await;
    match serde_json::to_string(&snap) {
        Ok(json) => no_cache_json(StatusCode::OK, json),
        Err(e) => no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e.to_string()}).to_string(),
        ),
    }
}

async fn api_storage_rescan(State(state): State<Arc<AppState>>) -> Response {
    if state.storage.trigger_scan_async() {
        no_cache_json(
            StatusCode::OK,
            r#"{"status":"ok","message":"已触发后台存储扫描"}"#.into(),
        )
    } else {
        no_cache_json(
            StatusCode::OK,
            r#"{"status":"busy","message":"扫描任务已在运行中"}"#.into(),
        )
    }
}

async fn api_get_config(State(state): State<Arc<AppState>>) -> Response {
    let pub_cfg = state.config.read().await.to_public();
    match serde_json::to_string(&pub_cfg) {
        Ok(json) => no_cache_json(StatusCode::OK, json),
        Err(e) => no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e.to_string()}).to_string(),
        ),
    }
}

async fn api_export_config(State(state): State<Arc<AppState>>) -> Response {
    let backup = state.config.read().await.to_backup();
    match serde_json::to_string_pretty(&backup) {
        Ok(json) => {
            let mut resp = no_cache_json(StatusCode::OK, json);
            resp.headers_mut().insert(
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"pocketnas-backup.json\""),
            );
            resp
        }
        Err(e) => no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e.to_string()}).to_string(),
        ),
    }
}

async fn api_import_config(
    State(state): State<Arc<AppState>>,
    Json(mut backup): Json<ConfigBackup>,
) -> Response {
    normalize_charge_limit(&mut backup.charge_limit);
    if backup.ui.services.order.is_empty() {
        backup.ui.services = ServicesUiConfig::default();
    }
    if backup.ui.remote_access.active_provider.is_empty() {
        backup.ui.remote_access.active_provider = "starvpn".into();
    }

    let pub_cfg = {
        let mut cfg = state.config.write().await;
        cfg.refresh_seconds = backup.refresh_seconds.clamp(1, 30);
        cfg.charge_limit = backup.charge_limit.clone();
        cfg.openlist = backup.openlist.clone();
        cfg.ui = backup.ui;
        if let Err(e) = save_config_atomic(&cfg, &state.config_path) {
            return no_cache_json(
                StatusCode::INTERNAL_SERVER_ERROR,
                serde_json::json!({"error": e.to_string()}).to_string(),
            );
        }
        cfg.to_public()
    };

    state.charge_limiter.update_config(backup.charge_limit).await;
    state.openlist.update_config(backup.openlist).await;

    no_cache_json(
        StatusCode::OK,
        serde_json::json!({
            "status": "ok",
            "message": "配置备份已导入并生效",
            "config": pub_cfg
        })
        .to_string(),
    )
}

#[derive(Deserialize)]
struct SaveConfigReq {
    ui: UiConfig,
}

async fn api_save_config(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SaveConfigReq>,
) -> Response {
    let mut cfg = state.config.write().await;
    cfg.ui = req.ui;
    if let Err(e) = save_config_atomic(&cfg, &state.config_path) {
        return no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e.to_string()}).to_string(),
        );
    }
    no_cache_json(
        StatusCode::OK,
        r#"{"status":"ok","message":"配置已保存并持久化"}"#.into(),
    )
}

#[derive(Deserialize)]
struct FtpSecurityUpdate {
    enabled: bool,
    username: String,
    #[serde(default)]
    password: String,
    read_only: bool,
}

#[derive(Deserialize)]
struct ChargeLimitUpdate {
    enabled: bool,
    stop_percent: u8,
    resume_percent: u8,
    #[serde(default)]
    max_temp_c: Option<u8>,
    #[serde(default)]
    resume_temp_c: Option<u8>,
}

#[derive(Deserialize)]
struct WebAuthUpdate {
    enabled: bool,
    #[serde(default)]
    password: String,
}

#[derive(Deserialize)]
struct SecuritySettingsReq {
    ftp_auth: Option<FtpSecurityUpdate>,
    charge_limit: Option<ChargeLimitUpdate>,
    web_auth: Option<WebAuthUpdate>,
}

async fn api_save_security_settings(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SecuritySettingsReq>,
) -> Response {
    let mut cfg = state.config.write().await;

    if let Some(ftp_upd) = req.ftp_auth {
        cfg.ftp_auth.enabled = ftp_upd.enabled;
        cfg.ftp_auth.read_only = ftp_upd.read_only;
        if !ftp_upd.username.trim().is_empty() {
            cfg.ftp_auth.username = ftp_upd.username.trim().to_string();
        }
        if !ftp_upd.password.is_empty() {
            cfg.ftp_auth.password = crypto::hash_password(&ftp_upd.password);
        }
        if cfg.ftp_auth.enabled && cfg.ftp_auth.password.is_empty() {
            return no_cache_json(
                StatusCode::BAD_REQUEST,
                r#"{"error":"启用 FTP 认证前请先设置密码"}"#.into(),
            );
        }
        // Hot-reload live FTP auth & bump generation to revoke stale sessions immediately
        *state.ftp_auth_live.write().await = cfg.ftp_auth.clone();
        state.ftp_auth_gen.fetch_add(1, Ordering::AcqRel);
    }

    if let Some(cl_upd) = req.charge_limit {
        cfg.charge_limit.enabled = cl_upd.enabled;
        cfg.charge_limit.stop_percent = cl_upd.stop_percent;
        cfg.charge_limit.resume_percent = cl_upd.resume_percent;
        if let Some(max_t) = cl_upd.max_temp_c {
            cfg.charge_limit.max_temp_c = max_t;
        }
        if let Some(res_t) = cl_upd.resume_temp_c {
            cfg.charge_limit.resume_temp_c = res_t;
        }
        normalize_charge_limit(&mut cfg.charge_limit);
        state.charge_limiter.update_config(cfg.charge_limit.clone()).await;
    }

    if let Some(wa_upd) = req.web_auth {
        cfg.web_auth.enabled = wa_upd.enabled;
        if !wa_upd.password.is_empty() {
            cfg.web_auth.password = crypto::hash_password(&wa_upd.password);
            // Invalidate old sessions and clear lockout on password change
            state.auth_tokens.write().await.clear();
            state.login_guard.write().await.record_success();
        }
        if cfg.web_auth.enabled && cfg.web_auth.password.is_empty() {
            return no_cache_json(
                StatusCode::BAD_REQUEST,
                r#"{"error":"启用控制台访问锁前请先设置密码"}"#.into(),
            );
        }
    }

    if let Err(e) = save_config_atomic(&cfg, &state.config_path) {
        return no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e.to_string()}).to_string(),
        );
    }

    no_cache_json(
        StatusCode::OK,
        serde_json::json!({
            "status": "ok",
            "message": "安全与电源策略已保存并即时生效",
            "config": cfg.to_public()
        })
        .to_string(),
    )
}

async fn api_get_clipboard(State(state): State<Arc<AppState>>) -> Response {
    let data = state.clipboard.read().await.clone();
    no_cache_json(
        StatusCode::OK,
        serde_json::to_string(&data).unwrap_or_default(),
    )
}

#[derive(Deserialize)]
struct ClipboardReq {
    text: String,
}

async fn api_set_clipboard(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ClipboardReq>,
) -> Response {
    if req.text.len() > 65536 {
        return no_cache_json(
            StatusCode::PAYLOAD_TOO_LARGE,
            r#"{"error":"文本长度不能超过 64 KB"}"#.into(),
        );
    }
    let next = ClipboardData {
        text: req.text,
        updated_at: Local::now().format("%H:%M:%S").to_string(),
    };
    *state.clipboard.write().await = next.clone();
    no_cache_json(
        StatusCode::OK,
        serde_json::to_string(&next).unwrap_or_default(),
    )
}

async fn api_openlist_status(State(state): State<Arc<AppState>>) -> Response {
    let st = state.openlist.status().await;
    no_cache_json(
        StatusCode::OK,
        serde_json::to_string(&st).unwrap_or_default(),
    )
}

async fn api_openlist_start(State(state): State<Arc<AppState>>) -> Response {
    match state.openlist.start().await {
        Ok(msg) => no_cache_json(
            StatusCode::OK,
            serde_json::json!({"status":"ok","message":msg}).to_string(),
        ),
        Err(e) => no_cache_json(
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error":e}).to_string(),
        ),
    }
}

async fn api_openlist_stop(State(state): State<Arc<AppState>>) -> Response {
    match state.openlist.stop().await {
        Ok(msg) => no_cache_json(
            StatusCode::OK,
            serde_json::json!({"status":"ok","message":msg}).to_string(),
        ),
        Err(e) => no_cache_json(
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error":e}).to_string(),
        ),
    }
}

async fn api_openlist_restart(State(state): State<Arc<AppState>>) -> Response {
    match state.openlist.restart().await {
        Ok(msg) => no_cache_json(
            StatusCode::OK,
            serde_json::json!({"status":"ok","message":msg}).to_string(),
        ),
        Err(e) => no_cache_json(
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error":e}).to_string(),
        ),
    }
}

#[derive(Deserialize)]
struct OpenListInstallReq {
    #[serde(default)]
    mirror_prefix: String,
}

async fn api_openlist_install(
    State(state): State<Arc<AppState>>,
    Json(req): Json<OpenListInstallReq>,
) -> Response {
    let mirror = if !req.mirror_prefix.trim().is_empty() {
        req.mirror_prefix.trim().to_string()
    } else {
        state.config.read().await.openlist.mirror_prefix.clone()
    };
    match state.openlist.trigger_install_or_upgrade(mirror) {
        Ok(()) => no_cache_json(
            StatusCode::OK,
            r#"{"status":"ok","message":"已开始后台下载并安装 OpenList (ARM64)"}"#.into(),
        ),
        Err(e) => no_cache_json(
            StatusCode::CONFLICT,
            serde_json::json!({"error":e}).to_string(),
        ),
    }
}

#[derive(Deserialize)]
struct OpenListPassReq {
    #[serde(default)]
    password: String,
}

async fn api_openlist_password(
    State(state): State<Arc<AppState>>,
    Json(req): Json<OpenListPassReq>,
) -> Response {
    match state.openlist.set_admin_password(&req.password).await {
        Ok(msg) => no_cache_json(
            StatusCode::OK,
            serde_json::json!({"status":"ok","message":msg}).to_string(),
        ),
        Err(e) => no_cache_json(
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error":e}).to_string(),
        ),
    }
}

async fn api_openlist_config(
    State(state): State<Arc<AppState>>,
    Json(req): Json<OpenListConfig>,
) -> Response {
    {
        let mut cfg = state.config.write().await;
        cfg.openlist = req.clone();
        if let Err(e) = save_config_atomic(&cfg, &state.config_path) {
            return no_cache_json(
                StatusCode::INTERNAL_SERVER_ERROR,
                serde_json::json!({"error":e.to_string()}).to_string(),
            );
        }
    }
    state.openlist.update_config(req).await;
    no_cache_json(
        StatusCode::OK,
        r#"{"status":"ok","message":"OpenList 托管配置已保存"}"#.into(),
    )
}

async fn api_openlist_logs(State(state): State<Arc<AppState>>) -> Response {
    let (path, lines, content) = state.openlist.read_logs().await;
    no_cache_json(
        StatusCode::OK,
        serde_json::json!({"path": path, "lines": lines, "content": content}).to_string(),
    )
}

async fn api_clear_openlist_logs(State(state): State<Arc<AppState>>) -> Response {
    match state.openlist.clear_logs().await {
        Ok(()) => no_cache_json(
            StatusCode::OK,
            r#"{"status":"ok","message":"已清空 OpenList 日志"}"#.into(),
        ),
        Err(e) => no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e}).to_string(),
        ),
    }
}

async fn api_get_logs(State(state): State<Arc<AppState>>) -> Response {
    let path = state.log_path.clone();
    let (lines, tail) = tokio::task::spawn_blocking(move || {
        openlist::read_tail_lines(&path, 64 * 1024, 120)
            .unwrap_or_else(|| (1, "[提示] 暂无运行日志 (日志路径在模块运行后自动生成)".into()))
    })
    .await
    .unwrap_or_else(|_| (1, "[提示] 读取运行日志失败".into()));

    no_cache_json(
        StatusCode::OK,
        serde_json::json!({
            "path": state.log_path.to_string_lossy(),
            "lines": lines,
            "content": tail
        })
        .to_string(),
    )
}

async fn api_clear_logs(State(state): State<Arc<AppState>>) -> Response {
    if state.log_path.exists()
        && let Err(e) = tokio::fs::write(&state.log_path, b"").await
    {
        return no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e.to_string()}).to_string(),
        );
    }
    no_cache_json(
        StatusCode::OK,
        r#"{"status":"ok","message":"已清空运行日志"}"#.into(),
    )
}

async fn api_system_restart(State(state): State<Arc<AppState>>) -> Response {
    let openlist = Arc::clone(&state.openlist);
    let charge_limiter = Arc::clone(&state.charge_limiter);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(250)).await;
        let _ = openlist.stop().await;
        charge_limiter.restore_on_shutdown().await;
        std::process::exit(0);
    });
    no_cache_json(
        StatusCode::OK,
        r#"{"status":"ok","message":"正在平滑重启 PocketNAS 守护进程，看门狗将在 2 秒内拉起"}"#.into(),
    )
}

async fn api_system_reboot(State(state): State<Arc<AppState>>) -> Response {
    if !cfg!(target_os = "android") {
        return no_cache_json(
            StatusCode::BAD_REQUEST,
            r#"{"error":"非 Android 设备，已拦截重启指令"}"#.into(),
        );
    }
    let openlist = Arc::clone(&state.openlist);
    let charge_limiter = Arc::clone(&state.charge_limiter);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(400)).await;
        let _ = openlist.stop().await;
        charge_limiter.restore_on_shutdown().await;
        let _ = std::process::Command::new("/system/bin/svc")
            .args(["power", "reboot"])
            .status();
        let _ = std::process::Command::new("reboot").status();
    });
    no_cache_json(
        StatusCode::OK,
        r#"{"status":"ok","message":"已发送设备重启指令"}"#.into(),
    )
}

async fn api_get_services(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let (lan_ip, _, _) = telemetry::detect_interfaces();
    if let Some(id) = params.get("id") {
        if let Some(detail) = state.services.get_detail(id, &lan_ip).await {
            return no_cache_json(
                StatusCode::OK,
                serde_json::to_string(&detail).unwrap_or_default(),
            );
        }
        return no_cache_json(
            StatusCode::NOT_FOUND,
            r#"{"error":"service not found"}"#.into(),
        );
    }
    let list = state.services.get_snapshots(&lan_ip).await;
    no_cache_json(
        StatusCode::OK,
        serde_json::to_string(&list).unwrap_or_else(|_| "[]".into()),
    )
}

async fn api_add_service(
    State(state): State<Arc<AppState>>,
    Json(def): Json<ServiceDefinition>,
) -> Response {
    match state.services.add_custom(def).await {
        Ok(()) => no_cache_json(StatusCode::OK, r#"{"status":"ok"}"#.into()),
        Err(e) => no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e}).to_string(),
        ),
    }
}

async fn api_update_service(
    State(state): State<Arc<AppState>>,
    Json(def): Json<ServiceDefinition>,
) -> Response {
    match state.services.update_custom(def).await {
        Ok(()) => no_cache_json(StatusCode::OK, r#"{"status":"ok"}"#.into()),
        Err(e) => no_cache_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": e}).to_string(),
        ),
    }
}

async fn api_delete_service(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let Some(id) = params.get("id") else {
        return no_cache_json(StatusCode::BAD_REQUEST, r#"{"error":"missing id"}"#.into());
    };
    match state.services.delete_custom(id).await {
        Ok(()) => no_cache_json(StatusCode::OK, r#"{"status":"ok"}"#.into()),
        Err(e) => no_cache_json(
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error": e}).to_string(),
        ),
    }
}

async fn api_ping() -> Response {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    no_cache_json(StatusCode::OK, format!(r#"{{"pong":true,"time":{ms}}}"#))
}

async fn api_speedtest_download(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if state
        .speedtest_busy
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return no_cache_json(
            StatusCode::TOO_MANY_REQUESTS,
            r#"{"status":"busy","message":"已有测速任务正在运行，请稍候"}"#.into(),
        );
    }
    let guard = SpeedtestSlotGuard {
        flag: Arc::clone(&state.speedtest_busy),
    };

    let size_mb: usize = params
        .get("size")
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&n| n > 0 && n <= 1000)
        .unwrap_or(64);
    let total_bytes = size_mb * 1024 * 1024;

    let mut pattern = vec![0u8; 64 * 1024];
    for (i, b) in pattern.iter_mut().enumerate() {
        *b = (i % 256) as u8;
    }
    let stream = ZeroCopyChunkStream {
        remaining: total_bytes,
        chunk: Bytes::from(pattern),
        _guard: guard,
    };

    let mut resp = Response::new(Body::from_stream(stream));
    let h = resp.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store, no-cache, must-revalidate, max-age=0"),
    );
    if let Ok(len_val) = HeaderValue::from_str(&total_bytes.to_string()) {
        h.insert(header::CONTENT_LENGTH, len_val);
    }
    resp
}

async fn api_speedtest_upload(body: Body) -> Response {
    let start = Instant::now();
    let max_bytes: usize = 512 * 1024 * 1024;
    let mut received: usize = 0;

    let mut stream = body.into_data_stream();
    while let Some(chunk_res) = futures_util_next(&mut stream).await {
        match chunk_res {
            Ok(bytes) => {
                received = received.saturating_add(bytes.len());
                if received >= max_bytes {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let ms = start.elapsed().as_millis();
    no_cache_json(
        StatusCode::OK,
        format!(r#"{{"status":"ok","received_bytes":{received},"duration_ms":{ms}}}"#),
    )
}

async fn futures_util_next<S: Stream + Unpin>(stream: &mut S) -> Option<S::Item> {
    std::future::poll_fn(|cx| Pin::new(&mut *stream).poll_next(cx)).await
}

fn mime_for_path(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "webmanifest" => "application/manifest+json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

async fn serve_web_asset(State(state): State<Arc<AppState>>, uri: Uri) -> Response {
    let raw = uri.path().trim_start_matches('/');
    let rel = if raw.is_empty() { "index.html" } else { raw };

    if rel.contains("..") {
        return (StatusCode::BAD_REQUEST, "Invalid path").into_response();
    }

    if let Some(ref ext_dir) = state.external_web_dir {
        let candidate = ext_dir.join(rel);
        if candidate.is_file()
            && let Ok(bytes) = tokio::fs::read(&candidate).await
        {
            let mut resp = (StatusCode::OK, bytes).into_response();
            let h = resp.headers_mut();
            h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime_for_path(rel)));
            h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            return resp;
        }
    }

    if let Some(file) = EmbeddedWebAssets::get(rel) {
        let mut resp = (StatusCode::OK, file.data.into_owned()).into_response();
        let h = resp.headers_mut();
        h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime_for_path(rel)));
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        return resp;
    }

    (StatusCode::NOT_FOUND, "404 Not Found").into_response()
}
