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
            name: "AList / OpenList 文件管理".into(),
            builtin: true,
            process: "openlist,droid.alistlite".into(),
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
            process: "openlist,droid.alistlite".into(),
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
            process: "smbd0,smbd".into(),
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
    if let Ok(content) = fs::read_to_string(path)
        && let Ok(mut list) = serde_json::from_str::<Vec<ServiceDefinition>>(&content)
        && !list.is_empty()
    {
        // Auto-upgrade legacy alist process rule so built-in OpenList reports real PID/RSS
        for svc in &mut list {
            if (svc.id == "alist" || svc.id == "webdav") && svc.process == "droid.alistlite" {
                svc.process = "openlist,droid.alistlite".into();
            }
        }
        return list;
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
                if fields.len() >= 4
                    && fields[3] == "0A"
                    && let Some((_, hex_port)) = fields[1].split_once(':')
                    && let Ok(p) = u16::from_str_radix(hex_port, 16)
                {
                    ports.insert(p);
                }
            }
        }
    }
    ports
}

fn scan_proc_pids(wanted: &[String]) -> HashMap<String, u32> {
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
        let comm_low = fs::read_to_string(format!("/proc/{pid}/comm"))
            .map(|s| s.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let cmd_low = fs::read(format!("/proc/{pid}/cmdline"))
            .map(|bytes| {
                bytes
                    .split(|&b| b == 0)
                    .filter(|p| !p.is_empty())
                    .map(|p| String::from_utf8_lossy(p).to_ascii_lowercase())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();

        for kw in wanted {
            if !matched.contains_key(kw)
                && ((!comm_low.is_empty() && comm_low.contains(kw.as_str()))
                    || (!cmd_low.is_empty() && cmd_low.contains(kw.as_str())))
            {
                matched.insert(kw.clone(), pid);
            }
        }
    }
    matched
}

/// Parses `(utime + stime)` jiffies from `/proc/<pid>/stat`, safely handling process names
/// containing spaces or nested parentheses via `rfind(')')`.
pub fn parse_proc_stat_jiffies(stat_txt: &str) -> Option<u64> {
    let close_paren = stat_txt.rfind(')')?;
    let after = stat_txt.get(close_paren + 1..)?.trim_start();
    // Fields after ')': 0=state, 1=ppid, ..., 11=utime, 12=stime
    let mut fields = after.split_whitespace();
    let u_time = fields.nth(11)?.parse::<u64>().ok()?;
    let s_time = fields.next()?.parse::<u64>().ok()?;
    Some(u_time.saturating_add(s_time))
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

fn parse_keywords(spec: &str) -> Vec<String> {
    spec.split(',')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

fn collect_telemetry(inner: &mut ServiceMonitorInner) {
    let listening_ports = scan_listening_ports();
    let mut wanted_set = HashSet::new();
    for svc in &inner.services {
        if svc.enabled {
            for kw in parse_keywords(&svc.process) {
                wanted_set.insert(kw);
            }
        }
    }
    let wanted_vec: Vec<String> = wanted_set.into_iter().collect();
    let proc_pids = scan_proc_pids(&wanted_vec);
    let sys_total_cpu = read_sys_total_cpu();

    let mut active_pids = HashSet::new();
    let mut snapshots = Vec::with_capacity(inner.services.len());
    for def in &inner.services {
        if !def.enabled {
            continue;
        }

        let port_listening = def.port > 0 && listening_ports.contains(&def.port);
        let matched_pid = parse_keywords(&def.process)
            .into_iter()
            .find_map(|kw| proc_pids.get(&kw).copied())
            .unwrap_or(0);
        let proc_running = matched_pid > 0;
        if matched_pid > 0 {
            active_pids.insert(matched_pid);
        }

        let (is_running, mut status_text, mut status_class) = match def.detect.as_str() {
            "PROCESS" => (proc_running, "已停止".to_string(), "wait".to_string()),
            "PORT" => (port_listening, "已停止".to_string(), "wait".to_string()),
            "PROCESS_AND_PORT" => {
                if proc_running && !port_listening {
                    (false, "异常 (端口未监听)".to_string(), "err".to_string())
                } else {
                    (proc_running && port_listening, "已停止".to_string(), "wait".to_string())
                }
            }
            _ => (proc_running || port_listening, "已停止".to_string(), "wait".to_string()),
        };

        if is_running {
            status_text = "运行中".to_string();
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

            if let Ok(stat_txt) = fs::read_to_string(format!("/proc/{matched_pid}/stat"))
                && let Some(proc_jiffies) = parse_proc_stat_jiffies(&stat_txt)
            {
                let now = Instant::now();
                if let Some(prev) = inner.trackers.get(&matched_pid)
                    && sys_total_cpu > prev.last_sys_total
                    && now.duration_since(prev.last_check).as_secs_f64() >= 1.0
                {
                    let d_proc = proc_jiffies.saturating_sub(prev.last_proc_jiffies);
                    let d_sys = sys_total_cpu - prev.last_sys_total;
                    if d_sys > 0 {
                        cpu_pct = (d_proc as f64) * 100.0 / (d_sys as f64);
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

            if let Ok(meta) = fs::metadata(format!("/proc/{matched_pid}"))
                && let Ok(modified) = meta.modified()
                && let Ok(dur) = modified.elapsed()
            {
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

    // Prune exited PIDs so tracker map never leaks over months of uptime
    inner.trackers.retain(|pid, _| active_pids.contains(pid));
    inner.snapshots = snapshots;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_proc_stat_with_spaces_and_parens() {
        let sample = "1234 (Web Content (1)) S 1 1234 1234 0 -1 4194304 100 0 0 0 42 58 0 0 20 0 4 0";
        assert_eq!(parse_proc_stat_jiffies(sample), Some(100));
    }

    #[test]
    fn parses_comma_separated_keywords() {
        assert_eq!(
            parse_keywords("openlist, droid.alistlite , "),
            vec!["openlist".to_string(), "droid.alistlite".to_string()]
        );
    }
}
