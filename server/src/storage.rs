use chrono::Local;
use serde::Serialize;
use std::ffi::CString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::{Notify, RwLock};
use tokio::time::{Duration, sleep};

#[derive(Debug, Clone, Serialize)]
pub struct CategoryStatItem {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
    pub size_bytes: u64,
    pub size_format: String,
    pub percent: f64,
    pub used_percent: f64,
    pub file_count: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StorageDetailSnapshot {
    pub total_used_bytes: u64,
    pub total_free_bytes: u64,
    pub total_size_bytes: u64,
    pub total_used_format: String,
    pub total_free_format: String,
    pub total_size_format: String,
    pub used_percent: f64,
    pub free_percent: f64,
    pub last_scan_time: String,
    pub is_scanning: bool,
    pub categories: Vec<CategoryStatItem>,
}

pub fn format_file_size(bytes: u64) -> String {
    const TB: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn statfs_usage(path: &Path) -> Option<(u64, u64, u64)> {
    let c_path = CString::new(path.to_string_lossy().as_bytes()).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) };
    if rc != 0 {
        return None;
    }
    let frsize = if stat.f_frsize > 0 {
        stat.f_frsize as u64
    } else {
        stat.f_bsize as u64
    };
    let total = (stat.f_blocks as u64).saturating_mul(frsize);
    let free = (stat.f_bavail as u64).saturating_mul(frsize);
    let used = total.saturating_sub(free);
    Some((total, used, free))
}

fn default_categories() -> Vec<CategoryStatItem> {
    vec![
        CategoryStatItem { id: "video", name: "视频媒体", color: "#8b5cf6", size_bytes: 0, size_format: "0 B".into(), percent: 0.0, used_percent: 0.0, file_count: 0 },
        CategoryStatItem { id: "image", name: "图片相册", color: "#ec4899", size_bytes: 0, size_format: "0 B".into(), percent: 0.0, used_percent: 0.0, file_count: 0 },
        CategoryStatItem { id: "app", name: "应用和数据", color: "#f59e0b", size_bytes: 0, size_format: "0 B".into(), percent: 0.0, used_percent: 0.0, file_count: 0 },
        CategoryStatItem { id: "doc", name: "文档书籍", color: "#10b981", size_bytes: 0, size_format: "0 B".into(), percent: 0.0, used_percent: 0.0, file_count: 0 },
        CategoryStatItem { id: "audio", name: "音乐音频", color: "#ef4444", size_bytes: 0, size_format: "0 B".into(), percent: 0.0, used_percent: 0.0, file_count: 0 },
        CategoryStatItem { id: "archive", name: "压缩归档", color: "#06b6d4", size_bytes: 0, size_format: "0 B".into(), percent: 0.0, used_percent: 0.0, file_count: 0 },
        CategoryStatItem { id: "apk", name: "安装包 (APK)", color: "#3b82f6", size_bytes: 0, size_format: "0 B".into(), percent: 0.0, used_percent: 0.0, file_count: 0 },
        CategoryStatItem { id: "other", name: "系统数据 / 其他", color: "#64748b", size_bytes: 0, size_format: "0 B".into(), percent: 0.0, used_percent: 0.0, file_count: 0 },
    ]
}

fn classify_ext(ext: &str) -> &'static str {
    match ext {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" | "heif"
        | "avif" | "jxl" | "raw" | "dng" | "cr2" | "nef" | "arw" | "psd" | "tif" | "tiff" => "image",
        "mp3" | "flac" | "wav" | "aac" | "m4a" | "ogg" | "opus" | "ape" | "alac" | "aiff"
        | "dsd" | "dsf" | "dff" | "wma" | "amr" | "mid" | "midi" | "mka" => "audio",
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "ts" | "m2ts" | "mts"
        | "rmvb" | "rm" | "3gp" | "m4v" | "vob" | "iso" | "bdmv" | "f4v" => "video",
        "apk" | "apks" | "xapk" | "apkm" | "magisk" => "apk",
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "wps" | "et" | "dps"
        | "txt" | "epub" | "mobi" | "azw3" | "md" | "json" | "xml" | "csv" | "log" | "rtf"
        | "html" | "htm" => "doc",
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "7zip"
        | "cab" | "dmg" => "archive",
        _ => "other",
    }
}

pub struct StorageScanner {
    root_path: PathBuf,
    snapshot: RwLock<StorageDetailSnapshot>,
    scanning: AtomicBool,
    trigger: Notify,
}

impl StorageScanner {
    pub fn new(root_path: PathBuf) -> Arc<Self> {
        let initial = StorageDetailSnapshot {
            total_used_bytes: 0,
            total_free_bytes: 0,
            total_size_bytes: 0,
            total_used_format: "--".into(),
            total_free_format: "--".into(),
            total_size_format: "--".into(),
            used_percent: 0.0,
            free_percent: 0.0,
            last_scan_time: "等待扫描...".into(),
            is_scanning: false,
            categories: default_categories(),
        };
        let scanner = Arc::new(Self {
            root_path,
            snapshot: RwLock::new(initial),
            scanning: AtomicBool::new(false),
            trigger: Notify::new(),
        });

        let bg = Arc::clone(&scanner);
        tokio::spawn(async move {
            sleep(Duration::from_millis(500)).await;
            bg.perform_scan().await;

            let mut interval = tokio::time::interval(Duration::from_secs(30 * 60));
            interval.tick().await;
            loop {
                tokio::select! {
                    _ = interval.tick() => bg.perform_scan().await,
                    _ = bg.trigger.notified() => bg.perform_scan().await,
                }
            }
        });

        scanner
    }

    pub fn trigger_scan_async(&self) -> bool {
        if self.scanning.load(Ordering::Acquire) {
            return false;
        }
        self.trigger.notify_one();
        true
    }

    pub async fn get_snapshot(&self) -> StorageDetailSnapshot {
        self.snapshot.read().await.clone()
    }

    async fn perform_scan(&self) {
        if self
            .scanning
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }

        {
            let mut snap = self.snapshot.write().await;
            snap.is_scanning = true;
        }

        let root = self.root_path.clone();
        let computed = tokio::task::spawn_blocking(move || scan_blocking(&root))
            .await
            .ok();

        if let Some(new_snap) = computed {
            let mut snap = self.snapshot.write().await;
            *snap = new_snap;
        } else {
            let mut snap = self.snapshot.write().await;
            snap.is_scanning = false;
        }

        self.scanning.store(false, Ordering::Release);
    }
}

fn scan_blocking(root: &Path) -> StorageDetailSnapshot {
    let (total_bytes, used_bytes, free_bytes) = statfs_usage(root).unwrap_or((0, 0, 0));

    let mut sizes = [0u64; 8]; // video, image, app, doc, audio, archive, apk, other
    let mut counts = [0u64; 8];
    let android_prefix = root.join("Android");

    let mut stack = vec![root.to_path_buf()];
    let mut visited = 0u64;

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            visited += 1;
            if visited.is_multiple_of(1000) {
                std::thread::yield_now();
            }

            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let path = entry.path();
            if ft.is_dir() {
                stack.push(path);
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let sz = meta.len();

            if path.starts_with(&android_prefix) {
                sizes[2] += sz;
                counts[2] += 1;
                continue;
            }

            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();

            let idx = match classify_ext(&ext) {
                "video" => 0,
                "image" => 1,
                "app" => 2,
                "doc" => 3,
                "audio" => 4,
                "archive" => 5,
                "apk" => 6,
                _ => 7,
            };
            sizes[idx] += sz;
            counts[idx] += 1;
        }
    }

    let classified_sum: u64 = sizes.iter().sum();
    if used_bytes > classified_sum {
        sizes[7] += used_bytes - classified_sum;
    }

    let calc_total_pct = |sz: u64| {
        if total_bytes == 0 {
            0.0
        } else {
            (sz as f64) * 100.0 / (total_bytes as f64)
        }
    };
    let calc_used_pct = |sz: u64| {
        if used_bytes == 0 {
            0.0
        } else {
            (sz as f64) * 100.0 / (used_bytes as f64)
        }
    };

    let defs: [(&'static str, &'static str, &'static str); 8] = [
        ("video", "视频媒体", "#8b5cf6"),
        ("image", "图片相册", "#ec4899"),
        ("app", "应用和数据", "#f59e0b"),
        ("doc", "文档书籍", "#10b981"),
        ("audio", "音乐音频", "#ef4444"),
        ("archive", "压缩归档", "#06b6d4"),
        ("apk", "安装包 (APK)", "#3b82f6"),
        ("other", "系统数据 / 其他", "#64748b"),
    ];

    let categories = defs
        .iter()
        .enumerate()
        .map(|(i, &(id, name, color))| CategoryStatItem {
            id,
            name,
            color,
            size_bytes: sizes[i],
            size_format: format_file_size(sizes[i]),
            percent: calc_total_pct(sizes[i]),
            used_percent: calc_used_pct(sizes[i]),
            file_count: counts[i],
        })
        .collect();

    let (used_percent, free_percent) = if total_bytes > 0 {
        (
            (used_bytes as f64) * 100.0 / (total_bytes as f64),
            (free_bytes as f64) * 100.0 / (total_bytes as f64),
        )
    } else {
        (0.0, 0.0)
    };

    StorageDetailSnapshot {
        total_used_bytes: used_bytes,
        total_free_bytes: free_bytes,
        total_size_bytes: total_bytes,
        total_used_format: format_file_size(used_bytes),
        total_free_format: format_file_size(free_bytes),
        total_size_format: format_file_size(total_bytes),
        used_percent,
        free_percent,
        last_scan_time: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        is_scanning: false,
        categories,
    }
}
