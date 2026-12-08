use crate::config::FtpAuthConfig;
use chrono::{DateTime, Local};
use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, AsyncSeekExt, AsyncWriteExt, BufReader, SeekFrom};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::RwLock;
use tokio::time::timeout;

#[derive(Clone)]
pub struct FtpServerConfig {
    pub port: u16,
    pub pasv_min: u16,
    pub pasv_max: u16,
    pub root_dir: PathBuf,
    pub auth: Arc<RwLock<FtpAuthConfig>>,
}

pub fn spawn_ftp_server(cfg: FtpServerConfig) {
    let clean_root = fs::canonicalize(&cfg.root_dir).unwrap_or_else(|_| cfg.root_dir.clone());
    let pasv_cursor = Arc::new(AtomicU16::new(cfg.pasv_min));

    tokio::spawn(async move {
        let addr = format!("0.0.0.0:{}", cfg.port);
        let listener = match TcpListener::bind(&addr).await {
            Ok(l) => l,
            Err(e) => {
                eprintln!("[FTP] 端口 {} 监听失败: {e}", cfg.port);
                return;
            }
        };

        loop {
            match listener.accept().await {
                Ok((stream, _peer)) => {
                    let root = clean_root.clone();
                    let auth = Arc::clone(&cfg.auth);
                    let cursor = Arc::clone(&pasv_cursor);
                    let pasv_min = cfg.pasv_min;
                    let pasv_max = cfg.pasv_max;
                    tokio::spawn(async move {
                        let initial_auth = auth.read().await.clone();
                        let mut session = FtpSession::new(
                            stream,
                            root,
                            auth,
                            !initial_auth.enabled,
                            pasv_min,
                            pasv_max,
                            cursor,
                        );
                        session.run().await;
                    });
                }
                Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        }
    });
}

struct FtpSession {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
    local_ip: Option<IpAddr>,
    root_dir: PathBuf,
    cwd: String,
    auth_live: Arc<RwLock<FtpAuthConfig>>,
    authed: bool,
    pending_user: Option<String>,
    pasv_min: u16,
    pasv_max: u16,
    pasv_cursor: Arc<AtomicU16>,
    data_listener: Option<TcpListener>,
    rename_from: Option<PathBuf>,
    rest_offset: u64,
}

impl FtpSession {
    fn new(
        stream: TcpStream,
        root_dir: PathBuf,
        auth_live: Arc<RwLock<FtpAuthConfig>>,
        authed: bool,
        pasv_min: u16,
        pasv_max: u16,
        pasv_cursor: Arc<AtomicU16>,
    ) -> Self {
        let local_ip = stream.local_addr().ok().map(|a| a.ip());
        let (rh, wh) = stream.into_split();
        Self {
            reader: BufReader::new(rh),
            writer: wh,
            local_ip,
            root_dir,
            cwd: "/".into(),
            auth_live,
            authed,
            pending_user: None,
            pasv_min,
            pasv_max,
            pasv_cursor,
            data_listener: None,
            rename_from: None,
            rest_offset: 0,
        }
    }

    async fn send(&mut self, msg: &str) -> std::io::Result<()> {
        self.writer.write_all(msg.as_bytes()).await?;
        self.writer.write_all(b"\r\n").await?;
        Ok(())
    }

    async fn is_read_only(&self) -> bool {
        self.auth_live.read().await.read_only
    }

    async fn run(&mut self) {
        if self
            .send("220 PocketNAS Pro (Rust) Secure FTP Server Ready.")
            .await
            .is_err()
        {
            return;
        }

        let mut line = String::new();

        loop {
            line.clear();
            match self.reader.read_line(&mut line).await {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }

            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let (cmd_raw, arg) = match trimmed.split_once(' ') {
                Some((c, a)) => (c, a.trim()),
                None => (trimmed, ""),
            };
            let cmd = cmd_raw.to_ascii_uppercase();

            // Pre-auth commands (reads live auth config for instant hot-reload!)
            match cmd.as_str() {
                "USER" => {
                    self.pending_user = Some(arg.to_string());
                    let auth = self.auth_live.read().await;
                    if !auth.enabled {
                        self.authed = true;
                    }
                    drop(auth);
                    let _ = self.send("331 User name okay, need password.").await;
                    continue;
                }
                "PASS" => {
                    let auth = self.auth_live.read().await.clone();
                    if !auth.enabled {
                        self.authed = true;
                        let _ = self.send("230 User logged in, proceed.").await;
                    } else {
                        let user_ok = self.pending_user.as_deref() == Some(auth.username.as_str());
                        let pass_ok = !auth.password.is_empty() && arg == auth.password;
                        if user_ok && pass_ok {
                            self.authed = true;
                            let _ = self.send("230 User logged in, proceed.").await;
                        } else {
                            self.authed = false;
                            let _ = self.send("530 Login incorrect.").await;
                        }
                    }
                    continue;
                }
                "QUIT" => {
                    let _ = self.send("221 Goodbye.").await;
                    break;
                }
                "SYST" => {
                    let _ = self.send("215 UNIX Type: L8").await;
                    continue;
                }
                "FEAT" => {
                    let _ = self
                        .send("211-Features:\r\n UTF8\r\n SIZE\r\n PASV\r\n EPSV\r\n REST STREAM\r\n211 End")
                        .await;
                    continue;
                }
                "OPTS" | "NOOP" => {
                    let _ = self.send("200 Command okay.").await;
                    continue;
                }
                _ => {}
            }

            if !self.authed {
                let _ = self.send("530 Please login with USER and PASS.").await;
                continue;
            }

            // Enforce hot-reloaded read-only mode for all write/delete operations
            if matches!(
                cmd.as_str(),
                "STOR" | "DELE" | "RMD" | "XRMD" | "MKD" | "XMKD" | "RNFR" | "RNTO"
            ) && self.is_read_only().await
            {
                let _ = self.send("550 Server is in read-only mode.").await;
                continue;
            }

            match cmd.as_str() {
                "PWD" | "XPWD" => {
                    let msg = format!("257 \"{}\" is current directory.", self.cwd);
                    let _ = self.send(&msg).await;
                }
                "TYPE" => {
                    let msg = format!("200 Type set to {arg}.");
                    let _ = self.send(&msg).await;
                }
                "REST" => {
                    if let Ok(offset) = arg.parse::<u64>() {
                        self.rest_offset = offset;
                        let msg = format!("350 Restarting at {offset}. Send STORE or RETRIEVE.");
                        let _ = self.send(&msg).await;
                    } else {
                        let _ = self.send("501 Invalid REST offset.").await;
                    }
                }
                "CWD" | "XCWD" => {
                    match safe_resolve_path(&self.root_dir, &self.cwd, arg, false) {
                        Ok(target) if target.is_dir() => {
                            self.cwd = normalize_virtual_cwd(&self.cwd, arg);
                            let _ = self.send("250 Directory successfully changed.").await;
                        }
                        _ => {
                            let _ = self.send("550 Failed to change directory.").await;
                        }
                    }
                }
                "CDUP" | "XCUP" => {
                    self.cwd = normalize_virtual_cwd(&self.cwd, "..");
                    let msg = format!("250 Directory changed to {}", self.cwd);
                    let _ = self.send(&msg).await;
                }
                "PASV" => self.handle_pasv().await,
                "EPSV" => self.handle_epsv().await,
                "LIST" | "NLST" => self.handle_list(arg).await,
                "RETR" => self.handle_retr(arg).await,
                "STOR" => self.handle_stor(arg).await,
                "DELE" => match safe_resolve_path(&self.root_dir, &self.cwd, arg, false) {
                    Ok(target) if target != self.root_dir => {
                        if tokio::fs::remove_file(&target).await.is_ok() {
                            let _ = self.send("250 File deleted successfully.").await;
                        } else {
                            let _ = self.send("550 Delete failed.").await;
                        }
                    }
                    _ => {
                        let _ = self.send("550 Access denied.").await;
                    }
                },
                // RFC 959 safe RMD: only removes empty directories (prevents accidental whole-disk wipe!)
                "RMD" | "XRMD" => match safe_resolve_path(&self.root_dir, &self.cwd, arg, false) {
                    Ok(target) if target != self.root_dir => {
                        if tokio::fs::remove_dir(&target).await.is_ok() {
                            let _ = self.send("250 Directory removed.").await;
                        } else {
                            let _ = self
                                .send("550 Remove directory failed (directory must be empty).")
                                .await;
                        }
                    }
                    _ => {
                        let _ = self.send("550 Access denied.").await;
                    }
                },
                "MKD" | "XMKD" => match safe_resolve_path(&self.root_dir, &self.cwd, arg, true) {
                    Ok(target) => {
                        if tokio::fs::create_dir_all(&target).await.is_ok() {
                            let msg = format!("257 \"{arg}\" created.");
                            let _ = self.send(&msg).await;
                        } else {
                            let _ = self.send("550 Create directory failed.").await;
                        }
                    }
                    Err(_) => {
                        let _ = self.send("550 Access denied.").await;
                    }
                },
                "RNFR" => match safe_resolve_path(&self.root_dir, &self.cwd, arg, false) {
                    Ok(target) if target != self.root_dir && target.exists() => {
                        self.rename_from = Some(target);
                        let _ = self.send("350 Ready for destination name.").await;
                    }
                    _ => {
                        let _ = self.send("550 File not found or access denied.").await;
                    }
                },
                "RNTO" => {
                    let Some(src) = self.rename_from.take() else {
                        let _ = self.send("503 Bad sequence of commands.").await;
                        continue;
                    };
                    match safe_resolve_path(&self.root_dir, &self.cwd, arg, true) {
                        Ok(dst) if dst != self.root_dir => {
                            if tokio::fs::rename(&src, &dst).await.is_ok() {
                                let _ = self.send("250 Rename successful.").await;
                            } else {
                                let _ = self.send("550 Rename failed.").await;
                            }
                        }
                        _ => {
                            let _ = self.send("550 Access denied.").await;
                        }
                    }
                }
                "SIZE" => match safe_resolve_path(&self.root_dir, &self.cwd, arg, false) {
                    Ok(target) => match tokio::fs::metadata(&target).await {
                        Ok(meta) if meta.is_file() => {
                            let msg = format!("213 {}", meta.len());
                            let _ = self.send(&msg).await;
                        }
                        _ => {
                            let _ = self.send("550 Could not get file size.").await;
                        }
                    },
                    Err(_) => {
                        let _ = self.send("550 Access denied.").await;
                    }
                },
                _ => {
                    let _ = self.send("502 Command not implemented.").await;
                }
            }
        }
    }

    async fn bind_pasv_listener(&mut self) -> Option<(TcpListener, u16)> {
        self.data_listener = None;
        let span = self.pasv_max.saturating_sub(self.pasv_min).saturating_add(1);
        for _ in 0..span {
            let prev = self.pasv_cursor.fetch_add(1, Ordering::Relaxed);
            let port = self.pasv_min + ((prev.saturating_sub(self.pasv_min)) % span);
            if let Ok(l) = TcpListener::bind(("0.0.0.0", port)).await {
                if let Ok(local) = l.local_addr() {
                    return Some((l, local.port()));
                }
            }
        }
        let l = TcpListener::bind("0.0.0.0:0").await.ok()?;
        let port = l.local_addr().ok()?.port();
        Some((l, port))
    }

    async fn handle_pasv(&mut self) {
        let Some((listener, port)) = self.bind_pasv_listener().await else {
            let _ = self.send("425 Can't open passive connection.").await;
            return;
        };
        self.data_listener = Some(listener);

        let ip = match self.local_ip {
            Some(IpAddr::V4(v4)) if !v4.is_loopback() => v4,
            _ => Ipv4Addr::LOCALHOST,
        };
        let o = ip.octets();
        let p1 = port / 256;
        let p2 = port % 256;
        let msg = format!(
            "227 Entering Passive Mode ({},{},{},{},{},{})",
            o[0], o[1], o[2], o[3], p1, p2
        );
        let _ = self.send(&msg).await;
    }

    async fn handle_epsv(&mut self) {
        let Some((listener, port)) = self.bind_pasv_listener().await else {
            let _ = self.send("425 Can't open passive connection.").await;
            return;
        };
        self.data_listener = Some(listener);
        let msg = format!("229 Entering Extended Passive Mode (|||{port}|)");
        let _ = self.send(&msg).await;
    }

    async fn accept_data_conn(&mut self) -> Option<TcpStream> {
        let listener = self.data_listener.take()?;
        match timeout(Duration::from_secs(10), listener.accept()).await {
            Ok(Ok((stream, _))) => Some(stream),
            _ => None,
        }
    }

    async fn handle_list(&mut self, arg: &str) {
        let clean_arg = if arg.starts_with('-') { "" } else { arg };
        let Ok(target) = safe_resolve_path(&self.root_dir, &self.cwd, clean_arg, false) else {
            let _ = self.send("550 Access denied.").await;
            return;
        };
        let Ok(mut rd) = tokio::fs::read_dir(&target).await else {
            let _ = self.send("550 Cannot read directory.").await;
            return;
        };

        let _ = self
            .send("150 Opening ASCII mode data connection for file list.")
            .await;
        let Some(mut d_conn) = self.accept_data_conn().await else {
            let _ = self.send("425 Data connection failed.").await;
            return;
        };

        let mut buf = String::new();
        while let Ok(Some(entry)) = rd.next_entry().await {
            let Ok(meta) = entry.metadata().await else {
                continue;
            };
            let mode = if meta.is_dir() {
                "drwxrwxrwx"
            } else {
                "-rw-rw-rw-"
            };
            let dt: DateTime<Local> = meta
                .modified()
                .map(DateTime::<Local>::from)
                .unwrap_or_else(|_| Local::now());
            let name = entry.file_name().to_string_lossy().into_owned();
            buf.push_str(&format!(
                "{mode} 1 owner group {:10} {} {name}\r\n",
                meta.len(),
                dt.format("%b %e %H:%M")
            ));
        }

        let _ = d_conn.write_all(buf.as_bytes()).await;
        let _ = d_conn.shutdown().await;
        let _ = self.send("226 Transfer complete.").await;
    }

    async fn handle_retr(&mut self, arg: &str) {
        let offset = std::mem::take(&mut self.rest_offset);
        let Ok(target) = safe_resolve_path(&self.root_dir, &self.cwd, arg, false) else {
            let _ = self.send("550 Access denied.").await;
            return;
        };
        let Ok(mut file) = File::open(&target).await else {
            let _ = self.send("550 File not found.").await;
            return;
        };
        if offset > 0 && file.seek(SeekFrom::Start(offset)).await.is_err() {
            let _ = self.send("550 Seek failed.").await;
            return;
        }

        let _ = self.send("150 Opening BINARY mode data connection.").await;
        let Some(mut d_conn) = self.accept_data_conn().await else {
            let _ = self.send("425 Data connection failed.").await;
            return;
        };

        let _ = tokio::io::copy(&mut file, &mut d_conn).await;
        let _ = d_conn.shutdown().await;
        let _ = self.send("226 Transfer complete.").await;
    }

    async fn handle_stor(&mut self, arg: &str) {
        let offset = std::mem::take(&mut self.rest_offset);
        let Ok(target) = safe_resolve_path(&self.root_dir, &self.cwd, arg, true) else {
            let _ = self.send("550 Access denied.").await;
            return;
        };

        let mut opts = tokio::fs::OpenOptions::new();
        opts.write(true).create(true);
        if offset == 0 {
            opts.truncate(true);
        }
        let Ok(mut file) = opts.open(&target).await else {
            let _ = self.send("550 Cannot create file.").await;
            return;
        };
        if offset > 0 && file.seek(SeekFrom::Start(offset)).await.is_err() {
            let _ = self.send("550 Seek failed.").await;
            return;
        }

        let _ = self.send("150 Ok to send data.").await;
        let Some(mut d_conn) = self.accept_data_conn().await else {
            let _ = self.send("425 Data connection failed.").await;
            return;
        };

        let _ = tokio::io::copy(&mut d_conn, &mut file).await;
        let _ = file.flush().await;
        let _ = self.send("226 Transfer complete.").await;
    }
}

fn normalize_virtual_cwd(cwd: &str, user_path: &str) -> String {
    let combined = if user_path.starts_with('/') {
        PathBuf::from(user_path)
    } else {
        PathBuf::from(cwd).join(user_path)
    };
    let mut parts: Vec<String> = Vec::new();
    for comp in combined.components() {
        match comp {
            Component::Normal(os) => parts.push(os.to_string_lossy().into_owned()),
            Component::ParentDir => {
                parts.pop();
            }
            _ => {}
        }
    }
    if parts.is_empty() {
        "/".into()
    } else {
        format!("/{}", parts.join("/"))
    }
}

pub fn safe_resolve_path(
    clean_root: &Path,
    cwd: &str,
    user_path: &str,
    for_creation: bool,
) -> Result<PathBuf, &'static str> {
    let virt = normalize_virtual_cwd(cwd, user_path);
    let rel = virt.trim_start_matches('/');
    let target = if rel.is_empty() {
        clean_root.to_path_buf()
    } else {
        clean_root.join(rel)
    };

    if !target.starts_with(clean_root) {
        return Err("path outside root");
    }

    if let Ok(meta) = fs::symlink_metadata(&target) {
        if meta.file_type().is_symlink() {
            let real = fs::canonicalize(&target).map_err(|_| "invalid symlink")?;
            if !real.starts_with(clean_root) {
                return Err("symlink escape");
            }
            return Ok(real);
        }
        return Ok(target);
    }

    if for_creation {
        if let Some(parent) = target.parent() {
            if let Ok(real_parent) = fs::canonicalize(parent) {
                if !real_parent.starts_with(clean_root) {
                    return Err("parent symlink escape");
                }
            }
        }
    }

    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_traversal_is_blocked() {
        let root = std::env::temp_dir().join(format!("pocketnas_ftp_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&root);
        let clean = fs::canonicalize(&root).unwrap();

        let p = safe_resolve_path(&clean, "/", "../../../../etc/passwd", false).unwrap();
        assert!(p.starts_with(&clean));
        assert_eq!(p, clean.join("etc/passwd"));

        let _ = fs::remove_dir_all(&root);
    }
}
