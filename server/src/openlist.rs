//! Built-in OpenList (AList) Lifecycle Manager.
//!
//! Supports BOTH:
//! - Full Edition: pre-bundled `<module_root>/bin/openlist` auto-started on boot.
//! - Lite Edition: on-demand 1-click download/upgrade from OpenListTeam/OpenList.
//!
//! Automatically detects external AListLite on port 5244 to prevent port conflicts.

use crate::config::OpenListConfig;
use serde::Serialize;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::sync::RwLock;
use tokio::time::{Duration, timeout};

const UPSTREAM_RELEASE_URL: &str =
    "https://github.com/OpenListTeam/OpenList/releases/latest/download/openlist-android-arm64.tar.gz";
const MAX_LOG_SIZE_BEFORE_ROTATE: u64 = 256 * 1024;
const LOG_TAIL_READ_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct OpenListStatus {
    pub installed: bool,
    pub edition: &'static str, // "bundled" | "downloaded" | "none"
    pub binary_path: String,
    pub data_dir: String,
    pub version: String,
    pub running: bool,
    pub managed_by_us: bool,
    pub external_detected: bool,
    pub pid: u32,
    pub port: u16,
    pub auto_start: bool,
    pub mirror_prefix: String,
    pub downloading: bool,
    pub progress_msg: String,
    pub last_error: String,
}

struct ManagedState {
    child: Option<Child>,
    version_cache: String,
    progress_msg: String,
    last_error: String,
}

pub struct OpenListManager {
    module_root: PathBuf,
    persistent_bin: PathBuf,
    bundled_bin: PathBuf,
    data_dir: PathBuf,
    pid_file: PathBuf,
    log_path: PathBuf,
    port: u16,
    cfg: RwLock<OpenListConfig>,
    state: RwLock<ManagedState>,
    downloading: AtomicBool,
}

impl OpenListManager {
    pub fn new(module_root: PathBuf, port: u16, initial_cfg: OpenListConfig) -> Arc<Self> {
        let (persistent_bin, data_dir) = if cfg!(target_os = "android") {
            (
                PathBuf::from("/data/adb/pocket_nas_data/bin/openlist"),
                PathBuf::from("/data/adb/pocket_nas_data/openlist"),
            )
        } else {
            (
                module_root.join("bin/openlist"),
                module_root.join("data/openlist"),
            )
        };
        let bundled_bin = module_root.join("bin/openlist");
        let pid_file = data_dir.join("openlist.pid");
        let log_path = module_root.join("logs/openlist.log");

        let mgr = Arc::new(Self {
            module_root,
            persistent_bin,
            bundled_bin,
            data_dir,
            pid_file,
            log_path,
            port,
            cfg: RwLock::new(initial_cfg),
            state: RwLock::new(ManagedState {
                child: None,
                version_cache: String::new(),
                progress_msg: String::new(),
                last_error: String::new(),
            }),
            downloading: AtomicBool::new(false),
        });

        // Probe version & auto-start on boot if installed + enabled
        let bg = Arc::clone(&mgr);
        tokio::spawn(async move {
            bg.refresh_version().await;
            let auto_start = bg.cfg.read().await.auto_start;
            if auto_start
                && bg.resolve_binary().is_some()
                && let Err(e) = bg.start().await
            {
                let mut st = bg.state.write().await;
                st.last_error = e;
            }
        });

        mgr
    }

    pub fn resolve_binary(&self) -> Option<(PathBuf, &'static str)> {
        let has_persistent = self.persistent_bin.is_file() && self.persistent_bin != self.bundled_bin;
        let has_bundled = self.bundled_bin.is_file();

        match (has_persistent, has_bundled) {
            (true, true) => {
                // Prefer whichever binary is newer so Full edition upgrades supersede old downloads
                let p_mtime = fs::metadata(&self.persistent_bin).and_then(|m| m.modified()).ok();
                let b_mtime = fs::metadata(&self.bundled_bin).and_then(|m| m.modified()).ok();
                if b_mtime > p_mtime {
                    Some((self.bundled_bin.clone(), "bundled"))
                } else {
                    Some((self.persistent_bin.clone(), "downloaded"))
                }
            }
            (true, false) => Some((self.persistent_bin.clone(), "downloaded")),
            (false, true) => Some((self.bundled_bin.clone(), "bundled")),
            (false, false) => None,
        }
    }

    async fn is_port_listening(&self) -> bool {
        timeout(
            Duration::from_millis(250),
            TcpStream::connect(("127.0.0.1", self.port)),
        )
        .await
        .map(|r| r.is_ok())
        .unwrap_or(false)
    }

    fn read_adopted_pid(&self) -> Option<u32> {
        let raw = fs::read_to_string(&self.pid_file).ok()?;
        let pid = raw.trim().parse::<u32>().ok()?;
        if pid == 0 {
            return None;
        }
        // Verify PID still belongs to an openlist process
        let cmdline = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
        let text = String::from_utf8_lossy(&cmdline).to_ascii_lowercase();
        if text.contains("openlist") {
            Some(pid)
        } else {
            let _ = fs::remove_file(&self.pid_file);
            None
        }
    }

    async fn check_managed_running(&self) -> Option<u32> {
        let mut st = self.state.write().await;
        if let Some(ref mut child) = st.child {
            match child.try_wait() {
                Ok(None) => return child.id(),
                _ => {
                    st.child = None;
                }
            }
        }
        drop(st);
        self.read_adopted_pid()
    }

    pub async fn refresh_version(&self) {
        let Some((bin, _)) = self.resolve_binary() else {
            return;
        };
        if let Ok(out) = Command::new(&bin).arg("version").output().await {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let t = line.trim();
                if t.starts_with("Version:") || t.starts_with('v') {
                    let ver = t.trim_start_matches("Version:").trim().to_string();
                    if !ver.is_empty() {
                        self.state.write().await.version_cache = ver;
                        return;
                    }
                }
            }
            if let Some(first) = text.lines().next() {
                let v = first.trim().to_string();
                if !v.is_empty() {
                    self.state.write().await.version_cache = v;
                }
            }
        }
    }

    pub async fn status(&self) -> OpenListStatus {
        let managed_pid = self.check_managed_running().await;
        let port_open = self.is_port_listening().await;
        let managed_by_us = managed_pid.is_some();
        let external_detected = !managed_by_us && port_open;

        let (installed, edition, binary_path) = match self.resolve_binary() {
            Some((p, ed)) => (true, ed, p.to_string_lossy().into_owned()),
            None => (false, "none", String::new()),
        };

        let cfg = self.cfg.read().await.clone();
        let st = self.state.read().await;

        OpenListStatus {
            installed,
            edition,
            binary_path,
            data_dir: self.data_dir.to_string_lossy().into_owned(),
            version: if st.version_cache.is_empty() {
                if installed { "已安装".into() } else { "--".into() }
            } else {
                st.version_cache.clone()
            },
            running: managed_by_us || external_detected,
            managed_by_us,
            external_detected,
            pid: managed_pid.unwrap_or(0),
            port: self.port,
            auto_start: cfg.auto_start,
            mirror_prefix: cfg.mirror_prefix,
            downloading: self.downloading.load(Ordering::Acquire),
            progress_msg: st.progress_msg.clone(),
            last_error: st.last_error.clone(),
        }
    }

    pub async fn update_config(&self, next: OpenListConfig) {
        *self.cfg.write().await = next;
    }

    pub async fn start(&self) -> Result<String, String> {
        if self.check_managed_running().await.is_some() {
            return Ok("OpenList 已在运行中".into());
        }
        if self.is_port_listening().await {
            return Err(format!(
                "端口 {} 已被外部服务（如 AListLite）占用，请先停止外部服务",
                self.port
            ));
        }

        let Some((bin, _)) = self.resolve_binary() else {
            return Err("尚未安装 OpenList 内核，请先点击「下载 / 更新」".into());
        };

        let _ = fs::create_dir_all(&self.data_dir);
        if let Some(log_parent) = self.log_path.parent() {
            let _ = fs::create_dir_all(log_parent);
        }

        // Rotate log file if it grew beyond 256 KB
        if let Ok(meta) = fs::metadata(&self.log_path)
            && meta.len() > MAX_LOG_SIZE_BEFORE_ROTATE
        {
            let _ = fs::write(&self.log_path, "");
        }

        let log_file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
            .map_err(|e| format!("无法打开日志文件: {e}"))?;
        let log_err = log_file
            .try_clone()
            .map_err(|e| format!("无法复制日志句柄: {e}"))?;

        let child = Command::new(&bin)
            .args(["server", "--data"])
            .arg(&self.data_dir)
            .stdout(Stdio::from(log_file))
            .stderr(Stdio::from(log_err))
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("启动 OpenList 失败: {e}"))?;

        let pid = child.id().unwrap_or(0);
        if pid > 0 {
            let _ = fs::write(&self.pid_file, pid.to_string());
        }
        {
            let mut st = self.state.write().await;
            st.child = Some(child);
            st.last_error.clear();
        }
        Ok(format!("OpenList 已启动 (PID: {pid})"))
    }

    pub async fn stop(&self) -> Result<String, String> {
        let mut child_opt = {
            let mut st = self.state.write().await;
            st.child.take()
        };
        if let Some(ref mut child) = child_opt {
            let _ = child.kill().await;
            let _ = child.wait().await;
            let _ = fs::remove_file(&self.pid_file);
            return Ok("内置 OpenList 已停止".into());
        }

        // Also handle an orphaned openlist process tracked by our PID file
        if let Some(adopted_pid) = self.read_adopted_pid() {
            #[cfg(unix)]
            unsafe {
                libc::kill(adopted_pid as libc::pid_t, libc::SIGTERM);
            }
            tokio::time::sleep(Duration::from_millis(350)).await;
            if self.read_adopted_pid() == Some(adopted_pid) {
                #[cfg(unix)]
                unsafe {
                    libc::kill(adopted_pid as libc::pid_t, libc::SIGKILL);
                }
            }
            let _ = fs::remove_file(&self.pid_file);
            return Ok("内置 OpenList 已停止".into());
        }

        if self.is_port_listening().await {
            return Err(format!(
                "端口 {} 由外部应用（如 AListLite）占用，请在对应 App 中停止",
                self.port
            ));
        }
        Ok("OpenList 未在运行".into())
    }

    pub async fn restart(&self) -> Result<String, String> {
        let _ = self.stop().await;
        tokio::time::sleep(Duration::from_millis(400)).await;
        self.start().await
    }

    pub async fn set_admin_password(&self, new_password: &str) -> Result<String, String> {
        let Some((bin, _)) = self.resolve_binary() else {
            return Err("尚未安装 OpenList 内核".into());
        };
        let _ = fs::create_dir_all(&self.data_dir);

        let mut cmd = Command::new(&bin);
        if new_password.trim().is_empty() {
            cmd.args(["admin", "random", "--data"]).arg(&self.data_dir);
        } else {
            cmd.args(["admin", "set", new_password.trim(), "--data"])
                .arg(&self.data_dir);
        }

        let out = cmd
            .output()
            .await
            .map_err(|e| format!("执行密码设置失败: {e}"))?;
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
        .trim()
        .to_string();

        if out.status.success() {
            Ok(if combined.is_empty() {
                "管理员密码已更新".into()
            } else {
                combined
            })
        } else {
            Err(if combined.is_empty() {
                "设置管理员密码失败".into()
            } else {
                combined
            })
        }
    }

    pub async fn read_logs(&self) -> (String, usize, String) {
        let path = self.log_path.clone();
        let (lines, tail) = tokio::task::spawn_blocking(move || {
            read_tail_lines(&path, LOG_TAIL_READ_BYTES, 120)
                .unwrap_or_else(|| (1, "[提示] 暂无 OpenList 运行日志".into()))
        })
        .await
        .unwrap_or_else(|_| (1, "[提示] 读取日志失败".into()));
        (self.log_path.to_string_lossy().into_owned(), lines, tail)
    }

    pub async fn clear_logs(&self) -> Result<(), String> {
        if self.log_path.exists() {
            tokio::fs::write(&self.log_path, b"")
                .await
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn trigger_install_or_upgrade(
        self: &Arc<Self>,
        mirror_prefix: String,
    ) -> Result<(), String> {
        let trimmed = mirror_prefix.trim();
        if !trimmed.is_empty()
            && !trimmed.starts_with("https://")
            && !trimmed.starts_with("http://")
        {
            return Err("镜像前缀必须以 https:// 或 http:// 开头（或留空直连）".into());
        }
        if self
            .downloading
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err("正在下载或更新 OpenList，请稍候...".into());
        }

        let mgr = Arc::clone(self);
        tokio::spawn(async move {
            let res = mgr.do_install(&mirror_prefix).await;
            {
                let mut st = mgr.state.write().await;
                match res {
                    Ok(msg) => {
                        st.progress_msg = msg;
                        st.last_error.clear();
                    }
                    Err(err) => {
                        st.progress_msg.clear();
                        st.last_error = err;
                    }
                }
            }
            mgr.downloading.store(false, Ordering::Release);
        });
        Ok(())
    }

    async fn do_install(&self, mirror_prefix: &str) -> Result<String, String> {
        let was_running = self.check_managed_running().await.is_some();
        let prefix = mirror_prefix.trim().trim_end_matches('/');
        let url = if prefix.is_empty() {
            UPSTREAM_RELEASE_URL.to_string()
        } else {
            format!("{prefix}/{UPSTREAM_RELEASE_URL}")
        };

        {
            let mut st = self.state.write().await;
            st.progress_msg = "正在下载 openlist-android-arm64.tar.gz ...".into();
            st.last_error.clear();
        }

        let tmp_dir = if cfg!(target_os = "android") {
            PathBuf::from("/data/local/tmp/pocketnas_openlist_dl")
        } else {
            self.module_root.join("data/tmp_openlist_dl")
        };
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).map_err(|e| format!("创建临时目录失败: {e}"))?;

        let archive_path = tmp_dir.join("openlist.tar.gz");
        download_file(&url, &archive_path).await?;

        {
            self.state.write().await.progress_msg = "下载完成，正在解压校验...".into();
        }

        let tar_status = Command::new("tar")
            .args(["-xzf"])
            .arg(&archive_path)
            .arg("-C")
            .arg(&tmp_dir)
            .status()
            .await
            .map_err(|e| format!("解压失败 (缺少 tar): {e}"))?;
        if !tar_status.success() {
            return Err("压缩包解压失败，请检查网络或更换镜像前缀后重试".into());
        }

        let Some(extracted) = find_extracted_binary(&tmp_dir) else {
            return Err("压缩包内未找到 openlist 可执行文件".into());
        };

        if was_running {
            let _ = self.stop().await;
        }

        let target_bin = &self.persistent_bin;
        if let Some(parent) = target_bin.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建安装目录失败: {e}"))?;
        }
        let target_tmp = target_bin.with_extension("new");
        fs::copy(&extracted, &target_tmp).map_err(|e| format!("写入二进制失败: {e}"))?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&target_tmp, fs::Permissions::from_mode(0o755));
        }

        fs::rename(&target_tmp, target_bin).map_err(|e| format!("替换二进制失败: {e}"))?;
        let _ = fs::remove_dir_all(&tmp_dir);

        self.refresh_version().await;

        if was_running || self.cfg.read().await.auto_start {
            let _ = self.start().await;
        }

        Ok("OpenList 安装 / 更新完成".into())
    }
}

/// Reads at most `max_bytes` from the tail of `path` and returns the last `max_lines` lines.
pub fn read_tail_lines(path: &Path, max_bytes: u64, max_lines: usize) -> Option<(usize, String)> {
    let mut file = fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let start_pos = len.saturating_sub(max_bytes);
    if start_pos > 0 {
        file.seek(SeekFrom::Start(start_pos)).ok()?;
    }
    let mut raw = Vec::with_capacity((len - start_pos) as usize);
    file.read_to_end(&mut raw).ok()?;
    let text = String::from_utf8_lossy(&raw);
    let mut lines: Vec<&str> = text.lines().collect();
    // Drop partial first line if we seeked into the middle of the file
    if start_pos > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    let keep_from = lines.len().saturating_sub(max_lines);
    let kept = &lines[keep_from..];
    Some((kept.len(), kept.join("\n")))
}

fn find_extracted_binary(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join("openlist");
    if direct.is_file() {
        return Some(direct);
    }
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let nested = p.join("openlist");
            if nested.is_file() {
                return Some(nested);
            }
        }
    }
    None
}

async fn download_file(url: &str, dst: &Path) -> Result<(), String> {
    if let Ok(status) = Command::new("curl")
        .args(["-fsSL", "--connect-timeout", "15", "-o"])
        .arg(dst)
        .arg("--")
        .arg(url)
        .status()
        .await
        && status.success()
        && dst.is_file()
    {
        return Ok(());
    }

    for bin in [
        "wget",
        "/data/adb/magisk/busybox",
        "/data/adb/ksu/bin/busybox",
        "/data/adb/ap/bin/busybox",
    ] {
        let mut cmd = Command::new(bin);
        if bin.ends_with("busybox") {
            cmd.arg("wget");
        }
        cmd.args(["-q", "-O"]).arg(dst).arg("--").arg(url);
        if let Ok(status) = cmd.status().await
            && status.success()
            && dst.is_file()
        {
            return Ok(());
        }
    }

    Err("下载失败：请检查网络连接，或填写 GitHub 镜像加速前缀（如 https://gh-proxy.com/）".into())
}
