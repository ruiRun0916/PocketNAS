//! Built-in OpenList (AList) Lifecycle Manager.
//!
//! Supports BOTH:
//! - Full Edition: pre-bundled `<module_root>/bin/openlist` auto-started on boot.
//! - Lite Edition: on-demand 1-click download/upgrade from OpenListTeam/OpenList.
//! Automatically detects external AListLite on port 5244 to prevent port conflicts.

use crate::config::OpenListConfig;
use serde::Serialize;
use std::fs;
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
        let log_path = module_root.join("logs/openlist.log");

        let mgr = Arc::new(Self {
            module_root,
            persistent_bin,
            bundled_bin,
            data_dir,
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
            if auto_start && bg.resolve_binary().is_some() {
                if let Err(e) = bg.start().await {
                    let mut st = bg.state.write().await;
                    st.last_error = e;
                }
            }
        });

        mgr
    }

    pub fn resolve_binary(&self) -> Option<(PathBuf, &'static str)> {
        if self.persistent_bin.is_file() && self.persistent_bin != self.bundled_bin {
            return Some((self.persistent_bin.clone(), "downloaded"));
        }
        if self.bundled_bin.is_file() {
            return Some((self.bundled_bin.clone(), "bundled"));
        }
        None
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
        None
    }

    pub async fn refresh_version(&self) {
        let Some((bin, _)) = self.resolve_binary() else {
            return;
        };
        if let Ok(out) = Command::new(&bin).arg("version").output().await {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let t = line.trim();
                if t.starts_with("Version:") || t.starts_with("v") {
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
            return Err("尚未安装 OpenList 内核，请先点击「一键下载安装」".into());
        };

        let _ = fs::create_dir_all(&self.data_dir);
        if let Some(log_parent) = self.log_path.parent() {
            let _ = fs::create_dir_all(log_parent);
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
            return Ok("内置 OpenList 已停止".into());
        }
        if self.is_port_listening().await {
            return Err("端口 5244 由外部应用（如 AListLite）占用，请在对应 App 中停止".into());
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
        let content = tokio::fs::read_to_string(&self.log_path)
            .await
            .unwrap_or_else(|_| "[提示] 暂无 OpenList 运行日志".into());
        let lines: Vec<&str> = content.lines().collect();
        let start = lines.len().saturating_sub(100);
        (
            self.log_path.to_string_lossy().into_owned(),
            lines.len().saturating_sub(start),
            lines[start..].join("\n"),
        )
    }

    pub fn trigger_install_or_upgrade(self: &Arc<Self>, mirror_prefix: String) -> Result<(), String> {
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

        let extracted = tmp_dir.join("openlist");
        if !extracted.is_file() {
            return Err("压缩包内未找到 openlist 可执行文件".into());
        }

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

async fn download_file(url: &str, dst: &Path) -> Result<(), String> {
    // Try curl first (standard on modern Android / Magisk / KSU / macOS)
    if let Ok(status) = Command::new("curl")
        .args(["-fsSL", "--connect-timeout", "15", "-o"])
        .arg(dst)
        .arg(url)
        .status()
        .await
    {
        if status.success() && dst.is_file() {
            return Ok(());
        }
    }

    // Fallback to busybox wget / wget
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
        cmd.args(["-q", "-O"]).arg(dst).arg(url);
        if let Ok(status) = cmd.status().await {
            if status.success() && dst.is_file() {
                return Ok(());
            }
        }
    }

    Err("下载失败：请检查网络连接，或填写 GitHub 镜像加速前缀（如 https://gh-proxy.com/）".into())
}
