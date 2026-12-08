use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime};
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceDefinition {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub builtin: bool,
    #[serde(default)]
    pub process: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default = "default_detect")]
    pub detect: String,
    #[serde(default)]
    pub web: bool,
    #[serde(default)]
    pub web_url: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_detect() -> String {
    "PROCESS_OR_PORT".into()
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceSnapshot {
    pub id: String,
    pub name: String,
    pub builtin: bool,
    pub running: bool,
    pub status_text: String,
    pub status_class: String,
    pub pid: u32,
    pub process: String,
    pub port: u16,
    pub port_listening: bool,
    pub process_running: bool,
    pub cpu_percent: f64,
    pub rss_mb: f64,
    pub uptime: String,
    pub web: bool,
    pub web_url: String,
    pub description: String,
    pub enabled: bool,
}

struct ProcTracker {
    last_proc_jiffies: u64,
    last_sys_total: u64,
    last_check: Instant,
}

struct ServiceMonitorInner {
    config_path: PathBuf,
    services: Vec<ServiceDefinition>,
    snapshots: Vec<ServiceSnapshot>,
    trackers: HashMap<u32, ProcTracker>,
}

pub struct ServiceMonitor {
    inner: RwLock<ServiceMonitorInner>,
}

impl ServiceMonitor {
    pub fn new(config_dir: &Path) -> Arc<Self> {
        let config_path = config_dir.join("services.json");
        let services = load_services_file(&config_path);
        let mut inner = ServiceMonitorInner {
            config_path,
            services,
            snapshots: Vec::new(),
            trackers: HashMap::new(),
        };
        collect_telemetry(&mut inner);
        Arc::new(Self {
            inner: RwLock::new(inner),
        })
    }

    pub async fn refresh(&self) {
        let mut inner = self.inner.write().await;
        collect_telemetry(&mut inner);
    }

    pub async fn get_snapshots(&self, cur_ip: &str) -> Vec<ServiceSnapshot> {
        let inner = self.inner.read().await;
        inner
            .snapshots
            .iter()
            .cloned()
            .map(|mut s| {
                s.web_url = s.web_url.replace("{ip}", cur_ip);
                s
            })
            .collect()
    }

    pub async fn get_detail(&self, id: &str, cur_ip: &str) -> Option<ServiceSnapshot> {
        let inner = self.inner.read().await;
        inner.snapshots.iter().find(|s| s.id == id).cloned().map(|mut s| {
            s.web_url = s.web_url.replace("{ip}", cur_ip);
            s
        })
    }

    pub async fn add_custom(&self, mut def: ServiceDefinition) -> Result<(), String> {
        let mut inner = self.inner.write().await;
        if def.id.trim().is_empty() {
            let ts = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            def.id = format!("custom_{ts}");
        }
        def.builtin = false;
        def.enabled = true;
        inner.services.push(def);
        save_services_file(&inner.config_path, &inner.services)?;
        collect_telemetry(&mut inner);
        Ok(())
    }

    pub async fn update_custom(&self, def: ServiceDefinition) -> Result<(), String> {
        let mut inner = self.inner.write().await;
        let Some(target) = inner.services.iter_mut().find(|s| s.id == def.id) else {
            return Err(format!("service not found: {}", def.id));
        };
        if target.builtin {
            target.enabled = def.enabled;
            target.description = def.description;
        } else {
            *target = def;
        }
        save_services_file(&inner.config_path, &inner.services)?;
        collect_telemetry(&mut inner);
        Ok(())
    }

    pub async fn delete_custom(&self, id: &str) -> Result<(), String> {
        let mut inner = self.inner.write().await;
        let Some(pos) = inner.services.iter().position(|s| s.id == id) else {
            return Err(format!("service not found: {id}"));
        };
        if inner.services[pos].builtin {
            return Err("内置服务不可删除".into());
        }
        inner.services.remove(pos);
        save_services_file(&inner.config_path, &inner.services)?;
        collect_telemetry(&mut inner);
        Ok(())
    }
}

fn default_services() -> Vec<ServiceDefinition> {
    vec![
        ServiceDefinition {
            id: "alist".into(),
            name: "AList 文件管理".into(),
            builtin: true,
            process: "droid.alistlite".into(),
            port: 5244,
            detect: "PROCESS_OR_PORT".into(),
            web: true,
            web_url: "http://{ip}:5244".into(),
            description: "网页浏览本地文件与挂载的网盘".into(),
            enabled: true,
        },
        ServiceDefinition {
            id: "webdav".into(),
            name: "WebDAV 挂载".into(),
            builtin: true,
            process: "droid.alistlite".into(),
            port: 5244,
            detect: "PORT".into(),
            web: true,
            web_url: "http://{ip}:5244/dav".into(),
            description: "供电脑磁盘映射或播放器直接挂载访问".into(),
            enabled: true,
        },
        ServiceDefinition {
            id: "ftp".into(),
            name: "FTP 文件传输".into(),
            builtin: true,
            process: "nas_server".into(),
            port: 2121,
            detect: "PROCESS_OR_PORT".into(),
            web: false,
            web_url: "ftp://{ip}:2121".into(),
            description: "局域网高速读写手机内部存储文件".into(),
            enabled: true,
        },
        ServiceDefinition {
            id: "fsend".into(),
            name: "文件闪传".into(),
            builtin: true,
            process: "fsend".into(),
            port: 2333,
            detect: "PORT".into(),
            web: true,
            web_url: "http://{ip}:2333".into(),
            description: "浏览器分类查看手机相册与互传文件".into(),
            enabled: true,
        },
        ServiceDefinition {
            id: "smb".into(),
            name: "SMB 局域网共享".into(),
            builtin: true,
            process: "smbd0".into(),
            port: 445,
            detect: "PORT".into(),
            web: false,
            web_url: "\\\\{ip}\\PocketNAS".into(),
            description: "Windows 网络邻居与局域网共享目录".into(),
            enabled: true,
        },
    ]
}

fn load_services_file(path: &Path) -> Vec<ServiceDefinition> {
    if let Ok(content) = fs::read_to_string(path) {
        if let Ok(list) = serde_json::from_str::<Vec<ServiceDefinition>>(&content) {
            if !list.is_empty() {
                return list;
            }
        }
    }
    let defs = default_services();
    let _ = save_services_file(path, &defs);
    defs
}

fn save_services_file(path: &Path, list: &[ServiceDefinition]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

fn scan_listening_ports() -> HashSet<u16> {
    let mut ports = HashSet::new();
    for file in ["/proc/net/tcp", "/proc/net/tcp6"] {
        if let Ok(content) = fs::read_to_string(file) {
            for line in content.lines().skip(1) {
                let fields: Vec<&str> = line.split_whitespace().collect();
                if fields.len() >= 4 && fields[3] == "0A" {
                    if let Some((_, hex_port)) = fields[1].split_once(':') {
                        if let Ok(p) = u16::from_str_radix(hex_port, 16) {
                            ports.insert(p);
                        }
                    }
                }
            }
        }
    }
    ports
}

fn scan_proc_pids(wanted: &HashSet<String>) -> HashMap<String, u32> {
    let mut matched = HashMap::new();
    if wanted.is_empty() {
        return matched;
    }
    let Ok(entries) = fs::read_dir("/proc") else {
        return matched;
    };
    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if pid == 0 {
            continue;
        }
        let comm_path = format!("/proc/{pid}/comm");
        if let Ok(comm) = fs::read_to_string(&comm_path) {
            let low = comm.trim().to_ascii_lowercase();
            if wanted.contains(&low) {
                matched.insert(low, pid);
            }
        }
        let cmd_path = format!("/proc/{pid}/cmdline");
        if let Ok(bytes) = fs::read(&cmd_path) {
            for part in bytes.split(|&b| b == 0) {
                if part.is_empty() {
                    continue;
                }
                let s = String::from_utf8_lossy(part).trim().to_ascii_lowercase();
                if wanted.contains(&s) {
                    matched.insert(s.clone(), pid);
                }
                if let Some(base) = Path::new(&s).file_name().and_then(|n| n.to_str()) {
                    if wanted.contains(base) {
                        matched.insert(base.to_string(), pid);
                    }
                }
            }
        }
    }
    matched
}

fn read_sys_total_cpu() -> u64 {
    let Ok(content) = fs::read_to_string("/proc/stat") else {
        return 0;
    };
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("cpu ") {
            return rest
                .split_whitespace()
                .filter_map(|s| s.parse::<u64>().ok())
                .sum();
        }
    }
    0
}

fn collect_telemetry(inner: &mut ServiceMonitorInner) {
    let listening_ports = scan_listening_ports();
    let wanted_procs: HashSet<String> = inner
        .services
        .iter()
        .filter(|s| s.enabled && !s.process.is_empty())
        .map(|s| s.process.to_ascii_lowercase())
        .collect();
    let proc_pids = scan_proc_pids(&wanted_procs);
    let sys_total_cpu = read_sys_total_cpu();

    let mut snapshots = Vec::with_capacity(inner.services.len());
    for def in &inner.services {
        if !def.enabled {
            continue;
        }

        let port_listening = def.port > 0 && listening_ports.contains(&def.port);
        let matched_pid = if !def.process.is_empty() {
            proc_pids
                .get(&def.process.to_ascii_lowercase())
                .copied()
                .unwrap_or(0)
        } else {
            0
        };
        let proc_running = matched_pid > 0;

        let (is_running, mut status_text, mut status_class) = match def.detect.as_str() {
            "PROCESS" => (proc_running, "○ 已停止".to_string(), "wait".to_string()),
            "PORT" => (port_listening, "○ 已停止".to_string(), "wait".to_string()),
            "PROCESS_AND_PORT" => {
                if proc_running && !port_listening {
                    (false, "⚠ 异常 (端口未监听)".to_string(), "err".to_string())
                } else {
                    (proc_running && port_listening, "○ 已停止".to_string(), "wait".to_string())
                }
            }
            _ => (proc_running || port_listening, "○ 已停止".to_string(), "wait".to_string()),
        };

        if is_running {
            status_text = "● 运行中".to_string();
            status_class = "ok".to_string();
        }

        let mut cpu_pct = 0.0f64;
        let mut rss_mb = 0.0f64;
        let mut uptime = "--".to_string();

        if matched_pid > 0 {
            if let Ok(status_txt) = fs::read_to_string(format!("/proc/{matched_pid}/status")) {
                for line in status_txt.lines() {
                    if let Some(rest) = line.strip_prefix("VmRSS:") {
                        if let Some(kb) = rest
                            .split_whitespace()
                            .next()
                            .and_then(|s| s.parse::<f64>().ok())
                        {
                            rss_mb = kb / 1024.0;
                        }
                        break;
                    }
                }
            }

            if let Ok(stat_txt) = fs::read_to_string(format!("/proc/{matched_pid}/stat")) {
                let fields: Vec<&str> = stat_txt.split_whitespace().collect();
                if fields.len() >= 15 {
                    let u_time = fields[13].parse::<u64>().unwrap_or(0);
                    let s_time = fields[14].parse::<u64>().unwrap_or(0);
                    let proc_jiffies = u_time + s_time;
                    let now = Instant::now();
                    if let Some(prev) = inner.trackers.get(&matched_pid) {
                        if sys_total_cpu > prev.last_sys_total
                            && now.duration_since(prev.last_check).as_secs_f64() >= 1.0
                        {
                            let d_proc = proc_jiffies.saturating_sub(prev.last_proc_jiffies);
                            let d_sys = sys_total_cpu - prev.last_sys_total;
                            if d_sys > 0 {
                                cpu_pct = (d_proc as f64) * 100.0 / (d_sys as f64);
                            }
                        }
                    }
                    inner.trackers.insert(
                        matched_pid,
                        ProcTracker {
                            last_proc_jiffies: proc_jiffies,
                            last_sys_total: sys_total_cpu,
                            last_check: now,
                        },
                    );
                }
            }

            if let Ok(meta) = fs::metadata(format!("/proc/{matched_pid}")) {
                if let Ok(modified) = meta.modified() {
                    if let Ok(dur) = modified.elapsed() {
                        let hrs = dur.as_secs() / 3600;
                        let mins = (dur.as_secs() % 3600) / 60;
                        uptime = if hrs >= 24 {
                            format!("{}天 {}小时", hrs / 24, hrs % 24)
                        } else if hrs > 0 {
                            format!("{hrs}小时 {mins}分")
                        } else {
                            format!("{mins}分")
                        };
                    }
                }
            }
        }

        snapshots.push(ServiceSnapshot {
            id: def.id.clone(),
            name: def.name.clone(),
            builtin: def.builtin,
            running: is_running,
            status_text,
            status_class,
            pid: matched_pid,
            process: def.process.clone(),
            port: def.port,
            port_listening,
            process_running: proc_running,
            cpu_percent: cpu_pct,
            rss_mb,
            uptime,
            web: def.web,
            web_url: def.web_url.clone(),
            description: def.description.clone(),
            enabled: def.enabled,
        });
    }

    inner.snapshots = snapshots;
}
