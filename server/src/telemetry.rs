use crate::battery::{BatteryHealthInfo, BatteryProvider};
use crate::charge_limit::{ChargeLimitStatus, ChargeLimiter};
use crate::config::Config;
use crate::hardware::{self, DetectedCluster, StaticHardwareInfo};
use crate::services::{ServiceMonitor, ServiceSnapshot};
use crate::storage::{self, StorageDetailSnapshot, StorageScanner};
use chrono::Local;
use serde::Serialize;
use std::collections::HashMap;
use std::ffi::CStr;
use std::fs;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{Notify, RwLock, broadcast};

#[derive(Debug, Clone, Serialize)]
pub struct StorageInfo {
    pub target: String,
    pub total: String,
    pub used: String,
    pub free: String,
    pub percent: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryInfo {
    pub total: String,
    pub used: String,
    pub free: String,
    pub percent: u32,
    pub zram: String,
    pub zram_percent: u32,
    pub cached: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CpuInfo {
    pub vendor: String,
    pub model: String,
    pub process_nm: u32,
    pub cores: u32,
    pub governor: String,
    pub usage: u32,
    pub gpu_model: String,
    pub clusters: Vec<DetectedCluster>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TempInfo {
    pub cpu: String,
    pub battery: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetworkInfo {
    pub interface: String,
    pub ip: String,
    pub mac: String,
    pub gateway: String,
    pub mtu: String,
    pub download: String,
    pub upload: String,
    pub total_download: String,
    pub total_upload: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RemoteAccessTelemetry {
    pub starvpn_detected: bool,
    pub starvpn_ip: String,
    pub starvpn_iface: String,
    pub tailscale_detected: bool,
    pub tailscale_ip: String,
    pub tailscale_iface: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceInfo {
    pub brand: String,
    pub model: String,
    pub market_name: String,
    pub android_version: String,
    pub kernel_version: String,
    pub selinux: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatusSnapshot {
    pub engine: &'static str,
    pub power_mode: String,
    pub device: DeviceInfo,
    pub system: String,
    pub kernel: String,
    pub selinux: String,
    pub uptime: String,
    pub loadavg: String,
    pub tasks: String,
    pub refresh_seconds: u64,
    pub storage: StorageInfo,
    pub storage_categories: StorageDetailSnapshot,
    pub memory: MemoryInfo,
    pub cpu: CpuInfo,
    pub temperature: TempInfo,
    pub network: NetworkInfo,
    pub remote_access: RemoteAccessTelemetry,
    pub services: Vec<ServiceSnapshot>,
    pub battery: BatteryHealthInfo,
    pub charge_limit: ChargeLimitStatus,
    pub time: String,
}

pub struct TelemetryEngine {
    snapshot: RwLock<StatusSnapshot>,
    last_access_epoch: AtomicU64,
    sse_clients: AtomicUsize,
    wake_notify: Notify,
    tx: broadcast::Sender<Arc<StatusSnapshot>>,
}

pub struct SseClientGuard {
    engine: Arc<TelemetryEngine>,
}

impl Drop for SseClientGuard {
    fn drop(&mut self) {
        self.engine.sse_clients.fetch_sub(1, Ordering::AcqRel);
        self.engine.last_access_epoch.store(now_epoch(), Ordering::Relaxed);
    }
}

pub struct TelemetryParams {
    pub hw: Arc<StaticHardwareInfo>,
    pub config: Arc<RwLock<Config>>,
    pub storage_scanner: Arc<StorageScanner>,
    pub service_monitor: Arc<ServiceMonitor>,
    pub charge_limiter: Arc<ChargeLimiter>,
    pub battery: BatteryProvider,
    pub storage_path: PathBuf,
    pub refresh_seconds: u64,
}

impl TelemetryEngine {
    pub fn start(params: TelemetryParams) -> Arc<Self> {
        let TelemetryParams {
            hw,
            config,
            storage_scanner,
            service_monitor,
            charge_limiter,
            mut battery,
            storage_path,
            refresh_seconds,
        } = params;

        let initial_storage_cats = StorageDetailSnapshot {
            total_used_bytes: 0,
            total_free_bytes: 0,
            total_size_bytes: 0,
            total_used_format: "--".into(),
            total_free_format: "--".into(),
            total_size_format: "--".into(),
            used_percent: 0.0,
            free_percent: 0.0,
            last_scan_time: "初始化中...".into(),
            is_scanning: true,
            categories: Vec::new(),
        };

        let initial = StatusSnapshot {
            engine: "Rust (Zero-GC Adaptive)",
            power_mode: "active".into(),
            device: DeviceInfo {
                brand: hw.brand.clone(),
                model: hw.model.clone(),
                market_name: hw.market_name.clone(),
                android_version: hw.android_version.clone(),
                kernel_version: hw.kernel_version.clone(),
                selinux: hw.selinux.clone(),
            },
            system: hw.android_version.clone(),
            kernel: hw.kernel_version.clone(),
            selinux: hw.selinux.clone(),
            uptime: "--".into(),
            loadavg: "--".into(),
            tasks: "--".into(),
            refresh_seconds,
            storage: StorageInfo {
                target: storage_path.to_string_lossy().to_string(),
                total: "--".into(),
                used: "--".into(),
                free: "--".into(),
                percent: "--".into(),
            },
            storage_categories: initial_storage_cats,
            memory: MemoryInfo {
                total: "--".into(),
                used: "--".into(),
                free: "--".into(),
                percent: 0,
                zram: "未开启".into(),
                zram_percent: 0,
                cached: "--".into(),
            },
            cpu: CpuInfo {
                vendor: hw.soc_vendor.clone(),
                model: hw.soc_model.clone(),
                process_nm: hw.process_nm,
                cores: hw.total_cpu_cores,
                governor: hardware::read_cpu_governor(),
                usage: 0,
                gpu_model: hw.gpu_model.clone(),
                clusters: hw.clusters.clone(),
            },
            temperature: TempInfo {
                cpu: "--".into(),
                battery: "--".into(),
            },
            network: NetworkInfo {
                interface: "wlan0".into(),
                ip: "127.0.0.1".into(),
                mac: "--".into(),
                gateway: "--".into(),
                mtu: "--".into(),
                download: "0 B/s".into(),
                upload: "0 B/s".into(),
                total_download: "0 KB".into(),
                total_upload: "0 KB".into(),
            },
            remote_access: RemoteAccessTelemetry::default(),
            services: Vec::new(),
            battery: BatteryHealthInfo::default(),
            charge_limit: ChargeLimitStatus {
                supported: false,
                enabled: false,
                stop_percent: 80,
                resume_percent: 50,
                max_temp_c: 42,
                resume_temp_c: 36,
                battery_temp_c: None,
                pause_reason: "none".into(),
                control_node: "--".into(),
                state: "disabled".into(),
            },
            time: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        };

        let (tx, _rx) = broadcast::channel(8);
        let engine = Arc::new(Self {
            snapshot: RwLock::new(initial),
            last_access_epoch: AtomicU64::new(now_epoch()),
            sse_clients: AtomicUsize::new(0),
            wake_notify: Notify::new(),
            tx,
        });

        let bg = Arc::clone(&engine);
        tokio::spawn(async move {
            let cpu_temp_path = discover_cpu_thermal_path();
            let mut prev_total_cpu = 0u64;
            let mut prev_idle_cpu = 0u64;
            let mut prev_core: HashMap<usize, (u64, u64)> = HashMap::new();
            let mut prev_rx = 0u64;
            let mut prev_tx = 0u64;
            let mut prev_time = Instant::now();
            let mut tick: u64 = 0;

            loop {
                let active_sse = bg.sse_clients.load(Ordering::Acquire);
                let idle_secs = now_epoch().saturating_sub(bg.last_access_epoch.load(Ordering::Relaxed));
                let is_eco = active_sse == 0 && idle_secs > 30;
                let now = Instant::now();
                let elapsed = now.duration_since(prev_time).as_secs_f64().max(0.2);

                // 1. CPU & per-core utilization
                let (cpu_usage, per_core) =
                    sample_cpu(&mut prev_total_cpu, &mut prev_idle_cpu, &mut prev_core);
                let live_clusters = hardware::calculate_cluster_usages(&hw.clusters, &per_core);

                // 2. Physical LAN interface + VPN virtual networks (single getifaddrs call)
                let (lan_ip, lan_iface, mut remote) = detect_interfaces();
                {
                    let cfg = config.read().await;
                    if remote.starvpn_ip.is_empty() && !cfg.ui.remote_access.starvpn.ip.trim().is_empty() {
                        remote.starvpn_ip = cfg.ui.remote_access.starvpn.ip.trim().to_string();
                    }
                    let manual_ts = cfg.ui.remote_access.tailscale.ip.trim();
                    if remote.tailscale_ip.is_empty() && !manual_ts.is_empty() {
                        remote.tailscale_ip = manual_ts.to_string();
                    }
                }

                // 3. Physical interface traffic only (fixes VPN double-counting!)
                let (net_iface, cur_rx, cur_tx) = sample_physical_net(&lan_iface);
                let (down_rate, up_rate) = if prev_rx > 0 && cur_rx >= prev_rx && elapsed >= 0.3 {
                    let rx_s = ((cur_rx - prev_rx) as f64 / elapsed) as u64;
                    let tx_s = ((cur_tx.saturating_sub(prev_tx)) as f64 / elapsed) as u64;
                    (format_bytes_rate(rx_s), format_bytes_rate(tx_s))
                } else {
                    ("0 B/s".into(), "0 B/s".into())
                };
                prev_rx = cur_rx;
                prev_tx = cur_tx;
                prev_time = now;

                // 4. Medium-frequency metrics (every 2 ticks or first tick)
                let do_medium = tick.is_multiple_of(2);
                let mem_uptime = if do_medium {
                    Some((read_memory(), read_loadavg(), read_uptime(), hardware::read_cpu_governor()))
                } else {
                    None
                };

                // 5. Thermal & battery (every 2 ticks, using cached paths)
                let bat_thermal = if do_medium {
                    let cpu_t = cpu_temp_path
                        .as_ref()
                        .and_then(|p| read_cpu_temp(p))
                        .unwrap_or_else(|| "--".into());
                    let bat = battery.collect();
                    Some((cpu_t, bat))
                } else {
                    None
                };

                // 6. Services & storage statfs (every 3 ticks or first tick)
                if tick.is_multiple_of(3) {
                    service_monitor.refresh().await;
                }
                let services_list = service_monitor.get_snapshots(&lan_ip).await;
                let storage_cats = storage_scanner.get_snapshot().await;
                let charge_status = charge_limiter.status().await;

                let storage_basic = if tick.is_multiple_of(10) {
                    storage::statfs_usage(&storage_path).map(|(total, used, free)| {
                        let pct = if total > 0 {
                            format!("{:.1}", (used as f64) * 100.0 / (total as f64))
                        } else {
                            "--".into()
                        };
                        StorageInfo {
                            target: storage_path.to_string_lossy().to_string(),
                            total: format_kb(total / 1024),
                            used: format_kb(used / 1024),
                            free: format_kb(free / 1024),
                            percent: pct,
                        }
                    })
                } else {
                    None
                };

                let (mac, mtu, gateway) = if tick.is_multiple_of(10) {
                    Some((
                        read_iface_attr(&net_iface, "address"),
                        read_iface_attr(&net_iface, "mtu"),
                        read_default_gateway(),
                    ))
                } else {
                    None
                }
                .unwrap_or_else(|| (String::new(), String::new(), String::new()));

                // Commit snapshot atomically
                {
                    let mut snap = bg.snapshot.write().await;
                    snap.power_mode = if is_eco { "eco_sleep".into() } else { "active".into() };
                    snap.cpu.usage = cpu_usage;
                    snap.cpu.clusters = live_clusters;
                    snap.network.interface = net_iface;
                    snap.network.ip = lan_ip;
                    snap.network.download = down_rate;
                    snap.network.upload = up_rate;
                    snap.network.total_download = format_traffic(cur_rx);
                    snap.network.total_upload = format_traffic(cur_tx);
                    if !mac.is_empty() {
                        snap.network.mac = mac;
                    }
                    if !mtu.is_empty() {
                        snap.network.mtu = mtu;
                    }
                    if !gateway.is_empty() {
                        snap.network.gateway = gateway;
                    }
                    snap.remote_access = remote;
                    snap.services = services_list;
                    snap.storage_categories = storage_cats;
                    snap.charge_limit = charge_status;
                    snap.time = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

                    if let Some((mem, (loadavg, tasks), uptime, gov)) = mem_uptime {
                        snap.memory = mem;
                        snap.loadavg = loadavg;
                        snap.tasks = tasks;
                        snap.uptime = uptime;
                        snap.cpu.governor = gov;
                    }
                    if let Some((cpu_t, bat)) = bat_thermal {
                        snap.temperature.cpu = cpu_t;
                        snap.temperature.battery = bat.temperature.clone();
                        snap.battery = bat;
                    }
                    if let Some(st) = storage_basic {
                        snap.storage = st;
                    }
                    if bg.tx.receiver_count() > 0 {
                        let _ = bg.tx.send(Arc::new(snap.clone()));
                    }
                }

                tick = tick.wrapping_add(1);

                // Adaptive sleep: 2s when dashboard is active, 60s Deep Eco Sleep when idle (woken immediately by Notify!)
                let sleep_dur = if is_eco {
                    Duration::from_secs(60)
                } else {
                    Duration::from_secs(refresh_seconds.clamp(1, 10))
                };

                tokio::select! {
                    _ = tokio::time::sleep(sleep_dur) => {}
                    _ = bg.wake_notify.notified() => {}
                }
            }
        });

        engine
    }

    pub async fn get_snapshot(&self) -> StatusSnapshot {
        let now = now_epoch();
        let prev = self.last_access_epoch.swap(now, Ordering::Relaxed);
        if now.saturating_sub(prev) > 30 {
            // Wake background collector immediately from Deep Eco Sleep
            self.wake_notify.notify_one();
        }
        self.snapshot.read().await.clone()
    }

    pub async fn subscribe_sse(
        self: &Arc<Self>,
    ) -> (StatusSnapshot, broadcast::Receiver<Arc<StatusSnapshot>>, SseClientGuard) {
        let prev_clients = self.sse_clients.fetch_add(1, Ordering::AcqRel);
        let now = now_epoch();
        let prev_access = self.last_access_epoch.swap(now, Ordering::Relaxed);
        if prev_clients == 0 || now.saturating_sub(prev_access) > 30 {
            self.wake_notify.notify_one();
        }
        let rx = self.tx.subscribe();
        let initial = self.snapshot.read().await.clone();
        let guard = SseClientGuard {
            engine: Arc::clone(self),
        };
        (initial, rx, guard)
    }
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn discover_cpu_thermal_path() -> Option<PathBuf> {
    let entries = fs::read_dir("/sys/class/thermal").ok()?;
    let mut fallback: Option<PathBuf> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if !name.to_string_lossy().starts_with("thermal_zone") {
            continue;
        }
        let temp_path = path.join("temp");
        if !temp_path.is_file() {
            continue;
        }
        if fallback.is_none() {
            fallback = Some(temp_path.clone());
        }
        if let Ok(t) = fs::read_to_string(path.join("type")) {
            let low = t.trim().to_ascii_lowercase();
            if (low.contains("cpu")
                || low.contains("soc")
                || low.contains("tsens")
                || low.contains("cluster"))
                && read_cpu_temp(&temp_path).is_some()
            {
                return Some(temp_path);
            }
        }
    }
    fallback
}

fn read_cpu_temp(path: &Path) -> Option<String> {
    let raw = fs::read_to_string(path).ok()?.trim().parse::<i64>().ok()?;
    if raw > 15_000 && raw < 120_000 {
        Some((raw / 1000).to_string())
    } else if raw > 15 && raw < 120 {
        Some(raw.to_string())
    } else {
        None
    }
}

fn sample_cpu(
    prev_total: &mut u64,
    prev_idle: &mut u64,
    prev_core: &mut HashMap<usize, (u64, u64)>,
) -> (u32, HashMap<usize, u32>) {
    let mut usage = 0u32;
    let mut per_core = HashMap::new();
    let Ok(content) = fs::read_to_string("/proc/stat") else {
        return (usage, per_core);
    };
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("cpu ") {
            let nums: Vec<u64> = rest
                .split_whitespace()
                .take(7)
                .filter_map(|s| s.parse::<u64>().ok())
                .collect();
            if nums.len() >= 5 {
                let total: u64 = nums.iter().sum();
                let idle = nums[3] + nums[4];
                if *prev_total > 0 && total > *prev_total {
                    let dt = total - *prev_total;
                    let di = idle.saturating_sub(*prev_idle);
                    if dt > di {
                        usage = ((dt - di) * 100 / dt) as u32;
                    }
                }
                *prev_total = total;
                *prev_idle = idle;
            }
        } else if let Some(rest) = line.strip_prefix("cpu") {
            let mut parts = rest.split_whitespace();
            if let Some(idx_str) = parts.next()
                && let Ok(idx) = idx_str.parse::<usize>()
            {
                let nums: Vec<u64> = parts
                    .take(7)
                    .filter_map(|s| s.parse::<u64>().ok())
                    .collect();
                if nums.len() >= 5 {
                    let total: u64 = nums.iter().sum();
                    let idle = nums[3] + nums[4];
                    if let Some(&(pt, pi)) = prev_core.get(&idx)
                        && total > pt
                    {
                        let dt = total - pt;
                        let di = idle.saturating_sub(pi);
                        if dt > di {
                            per_core.insert(idx, ((dt - di) * 100 / dt) as u32);
                        }
                    }
                    prev_core.insert(idx, (total, idle));
                }
            }
        }
    }
    (usage, per_core)
}

fn sample_physical_net(preferred_iface: &str) -> (String, u64, u64) {
    let Ok(content) = fs::read_to_string("/proc/net/dev") else {
        return (preferred_iface.to_string(), 0, 0);
    };
    let mut best: Option<(String, u64, u64)> = None;
    for line in content.lines().skip(2) {
        let Some((iface_raw, rest)) = line.split_once(':') else {
            continue;
        };
        let iface = iface_raw.trim();
        let fields: Vec<&str> = rest.split_whitespace().collect();
        if fields.len() < 9 {
            continue;
        }
        let rx = fields[0].parse::<u64>().unwrap_or(0);
        let tx = fields[8].parse::<u64>().unwrap_or(0);

        if iface == preferred_iface {
            return (iface.to_string(), rx, tx);
        }
        // Only physical interfaces as fallback (never sum VPN tunnels with physical iface)
        if matches!(iface, "wlan0" | "eth0" | "en0" | "rmnet_data0" | "rndis0" | "ap0")
            && best.is_none()
        {
            best = Some((iface.to_string(), rx, tx));
        }
    }
    best.unwrap_or_else(|| (preferred_iface.to_string(), 0, 0))
}

/// Returns true for local proxy/ad-block TUN addresses (Clash, Mihomo, Sing-box, AdGuard, link-local)
/// that must NOT be misidentified as StarVPN virtual mesh IPs.
fn is_proxy_tun_ip(octets: [u8; 4]) -> bool {
    // 198.18.0.0/15 (RFC 2544 benchmarking, commonly used by Clash/Sing-box fake-IP TUN)
    if octets[0] == 198 && (octets[1] == 18 || octets[1] == 19) {
        return true;
    }
    // Clash Meta / Mihomo default Android TUN
    if octets == [172, 19, 0, 1] {
        return true;
    }
    // AdGuard / local VPN filter TUN
    if octets == [172, 16, 0, 2] {
        return true;
    }
    // Link-local 169.254.0.0/16
    if octets[0] == 169 && octets[1] == 254 {
        return true;
    }
    false
}

pub fn detect_interfaces() -> (String, String, RemoteAccessTelemetry) {
    let mut remote = RemoteAccessTelemetry::default();
    let mut lan_ip: Option<String> = None;
    let mut lan_iface = "lo".to_string();
    let mut fallback_ip: Option<(String, String)> = None;

    unsafe {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut ifap) == 0 && !ifap.is_null() {
            let mut cur = ifap;
            while !cur.is_null() {
                let ifa = &*cur;
                if !ifa.ifa_addr.is_null()
                    && (ifa.ifa_flags as i32 & libc::IFF_UP) != 0
                    && (ifa.ifa_flags as i32 & libc::IFF_LOOPBACK) == 0
                    && (*ifa.ifa_addr).sa_family as i32 == libc::AF_INET
                {
                    let name = CStr::from_ptr(ifa.ifa_name).to_string_lossy().into_owned();
                    let lower = name.to_ascii_lowercase();
                    let sin = &*(ifa.ifa_addr as *const libc::sockaddr_in);
                    let ip = Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr));
                    let ip_str = ip.to_string();
                    let octets = ip.octets();

                    if !ip.is_loopback() {
                        // 1. Tailscale (100.64.0.0/10 or tailscale iface)
                        if lower.starts_with("tailscale")
                            || (octets[0] == 100 && (64..=127).contains(&octets[1]))
                        {
                            remote.tailscale_detected = true;
                            remote.tailscale_ip = ip_str;
                            remote.tailscale_iface = name;
                        } else if ip_str.starts_with("192.168.188.")
                            || lower.contains("star")
                            || lower.contains("edge")
                            || lower.contains("n2n")
                        {
                            // 2. StarVPN
                            remote.starvpn_detected = true;
                            remote.starvpn_ip = ip_str;
                            remote.starvpn_iface = name;
                        } else if lower.starts_with("tun")
                            || lower.starts_with("tap")
                            || lower.starts_with("utun")
                        {
                            if remote.starvpn_ip.is_empty()
                                && !lower.starts_with("utun")
                                && !is_proxy_tun_ip(octets)
                            {
                                remote.starvpn_detected = true;
                                remote.starvpn_ip = ip_str;
                                remote.starvpn_iface = name;
                            }
                        } else if !lower.starts_with("ppp")
                            && !lower.starts_with("dummy")
                            && !lower.starts_with("sit")
                            && !lower.starts_with("p2p")
                            && !lower.starts_with("awdl")
                            && !lower.starts_with("llw")
                            && !lower.starts_with("bridge")
                        {
                            if lan_ip.is_none()
                                && (lower.starts_with("wlan")
                                    || lower.starts_with("eth")
                                    || lower == "en0")
                            {
                                lan_ip = Some(ip_str);
                                lan_iface = name;
                            } else if fallback_ip.is_none() {
                                fallback_ip = Some((ip_str, name));
                            }
                        }
                    }
                }
                cur = ifa.ifa_next;
            }
            libc::freeifaddrs(ifap);
        }
    }

    if let Some(ip) = lan_ip {
        (ip, lan_iface, remote)
    } else if let Some((ip, name)) = fallback_ip {
        (ip, name, remote)
    } else {
        ("127.0.0.1".into(), "lo".into(), remote)
    }
}

fn read_iface_attr(iface: &str, attr: &str) -> String {
    fs::read_to_string(format!("/sys/class/net/{iface}/{attr}"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "--".into())
}

/// Parses Linux `/proc/net/route` hex gateway field (native-endian representation of network-order bytes).
fn parse_route_gateway_hex(hex: &str) -> Option<String> {
    let gw_hex = u32::from_str_radix(hex, 16).ok()?;
    if gw_hex == 0 {
        return None;
    }
    Some(Ipv4Addr::from(gw_hex.to_ne_bytes()).to_string())
}

fn read_default_gateway() -> String {
    let Ok(content) = fs::read_to_string("/proc/net/route") else {
        return "--".into();
    };
    for line in content.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 3
            && fields[1] == "00000000"
            && let Some(ip) = parse_route_gateway_hex(fields[2])
        {
            return ip;
        }
    }
    "--".into()
}

fn read_memory() -> MemoryInfo {
    let mut mem_total = 0u64;
    let mut mem_avail = 0u64;
    let mut swap_total = 0u64;
    let mut swap_free = 0u64;
    let mut cached = 0u64;
    let mut buffers = 0u64;

    if let Ok(content) = fs::read_to_string("/proc/meminfo") {
        for line in content.lines() {
            let mut parts = line.split_whitespace();
            let Some(key) = parts.next() else { continue };
            let Some(val) = parts.next().and_then(|s| s.parse::<u64>().ok()) else {
                continue;
            };
            match key {
                "MemTotal:" => mem_total = val,
                "MemAvailable:" => mem_avail = val,
                "SwapTotal:" => swap_total = val,
                "SwapFree:" => swap_free = val,
                "Cached:" => cached = val,
                "Buffers:" => buffers = val,
                _ => {}
            }
        }
    }

    let mem_used = mem_total.saturating_sub(mem_avail);
    let mem_pct = (mem_used * 100).checked_div(mem_total).unwrap_or(0) as u32;

    let (zram, zram_pct) = if swap_total > 0 {
        let used = swap_total.saturating_sub(swap_free);
        let pct = (used * 100 / swap_total) as u32;
        (format!("{} / {}", format_kb(used), format_kb(swap_total)), pct)
    } else {
        ("未开启".into(), 0)
    };

    MemoryInfo {
        total: format_kb(mem_total),
        used: format_kb(mem_used),
        free: format_kb(mem_avail),
        percent: mem_pct,
        zram,
        zram_percent: zram_pct,
        cached: format_kb(cached + buffers),
    }
}

fn read_loadavg() -> (String, String) {
    if let Ok(content) = fs::read_to_string("/proc/loadavg") {
        let f: Vec<&str> = content.split_whitespace().collect();
        if f.len() >= 4 {
            return (format!("{} / {} / {}", f[0], f[1], f[2]), f[3].to_string());
        }
    }
    ("--".into(), "--".into())
}

fn read_uptime() -> String {
    if let Ok(content) = fs::read_to_string("/proc/uptime")
        && let Some(sec) = content
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<f64>().ok())
    {
        let total = sec as u64;
        let days = total / 86400;
        let hrs = (total % 86400) / 3600;
        let mins = (total % 3600) / 60;
        return if days > 0 {
            format!("{days}天 {hrs}时 {mins}分")
        } else {
            format!("{hrs}小时 {mins}分")
        };
    }
    "--".into()
}

pub fn format_bytes_rate(b: u64) -> String {
    if b >= 1_073_741_824 {
        format!("{:.1} GB/s", b as f64 / 1_073_741_824.0)
    } else if b >= 1_048_576 {
        format!("{:.1} MB/s", b as f64 / 1_048_576.0)
    } else if b >= 1024 {
        format!("{} KB/s", b / 1024)
    } else {
        format!("{b} B/s")
    }
}

pub fn format_traffic(b: u64) -> String {
    if b >= 1_073_741_824 {
        format!("{:.1} GB", b as f64 / 1_073_741_824.0)
    } else if b >= 1_048_576 {
        format!("{:.1} MB", b as f64 / 1_048_576.0)
    } else {
        format!("{} KB", b / 1024)
    }
}

pub fn format_kb(kb: u64) -> String {
    if kb == 0 {
        return "--".into();
    }
    if kb >= 1_048_576 {
        format!("{:.1} GB", kb as f64 / 1_048_576.0)
    } else {
        format!("{} MB", kb / 1024)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_gateway_hex_decodes_host_order() {
        #[cfg(target_endian = "little")]
        {
            assert_eq!(
                parse_route_gateway_hex("0100A8C0"),
                Some("192.168.0.1".to_string())
            );
            assert_eq!(
                parse_route_gateway_hex("FE01A8C0"),
                Some("192.168.1.254".to_string())
            );
        }
        assert_eq!(parse_route_gateway_hex("00000000"), None);
    }

    #[test]
    fn proxy_tun_ips_are_excluded_from_starvpn() {
        assert!(is_proxy_tun_ip([198, 18, 0, 1]));
        assert!(is_proxy_tun_ip([198, 19, 255, 254]));
        assert!(is_proxy_tun_ip([172, 19, 0, 1]));
        assert!(is_proxy_tun_ip([172, 16, 0, 2]));
        assert!(is_proxy_tun_ip([169, 254, 1, 1]));
        assert!(!is_proxy_tun_ip([192, 168, 188, 10]));
        assert!(!is_proxy_tun_ip([10, 8, 0, 2]));
    }
}
