pub mod soc_db;

use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct DetectedCluster {
    pub cluster_id: usize,
    pub cores: u32,
    pub core_model: String,
    pub short_name: String,
    /// Human-readable role ("Prime", "Performance", "Efficiency")
    pub role: String,
    /// Microarchitecture label (alias of core_model for UI clarity)
    pub microarch: String,
    /// Maximum frequency in GHz (e.g. "2.84 GHz")
    pub max_freq_ghz: String,
    pub max_freq_mhz: u32,
    pub usage: u32,
    pub usage_percent: u32,
    pub cpus: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StaticHardwareInfo {
    pub brand: String,
    pub model: String,
    pub market_name: String,
    pub android_version: String,
    pub kernel_version: String,
    pub selinux: String,
    pub soc_vendor: String,
    pub soc_model: String,
    pub process_nm: u32,
    pub total_cpu_cores: u32,
    pub gpu_model: String,
    pub battery_design_mah: u32,
    pub detection_source: String,
    pub clusters: Vec<DetectedCluster>,
}

fn read_prop_map() -> HashMap<String, String> {
    let mut props = HashMap::new();
    let prop_paths = [
        "/system/build.prop",
        "/vendor/build.prop",
        "/vendor/etc/build.prop",
        "/product/build.prop",
        "/product/etc/build.prop",
        "/system_ext/build.prop",
        "/system_ext/etc/build.prop",
        "/odm/build.prop",
        "/odm/etc/build.prop",
        "/default.prop",
        "/prop.default",
    ];

    for path in prop_paths {
        if let Ok(content) = fs::read_to_string(path) {
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = trimmed.split_once('=') {
                    let k = k.trim();
                    let v = v.trim();
                    if !v.is_empty() && !props.contains_key(k) {
                        props.insert(k.to_string(), v.to_string());
                    }
                }
            }
        }
    }

    // One-time getprop fallback on modern Android (12-16) where build.prop may be split/restricted
    if cfg!(target_os = "android")
        && (!props.contains_key("ro.product.model") || !props.contains_key("ro.soc.model"))
    {
        for key in [
            "ro.product.brand",
            "ro.product.manufacturer",
            "ro.product.model",
            "ro.product.marketname",
            "ro.vendor.marketname",
            "ro.build.version.release",
            "ro.soc.model",
            "ro.board.platform",
            "ro.hardware",
        ] {
            if props.contains_key(key) {
                continue;
            }
            if let Ok(out) = std::process::Command::new("/system/bin/getprop")
                .arg(key)
                .output()
                && out.status.success()
            {
                let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !val.is_empty() {
                    props.insert(key.to_string(), val);
                }
            }
        }
    }

    props
}

pub fn read_selinux_status() -> String {
    match fs::read_to_string("/sys/fs/selinux/enforce") {
        Ok(val) => match val.trim() {
            "1" => "Enforcing".to_string(),
            "0" => "Permissive".to_string(),
            _ => "Unknown".to_string(),
        },
        Err(_) => "Disabled".to_string(),
    }
}

pub fn read_cpu_governor() -> String {
    fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

fn infer_cluster_role(core_model: &str, max_mhz: u32) -> &'static str {
    let lower = core_model.to_ascii_lowercase();
    if lower.contains("x1")
        || lower.contains("x2")
        || lower.contains("x3")
        || lower.contains("x4")
        || lower.contains("x925")
        || lower.contains("prime")
        || max_mhz >= 2800
    {
        "超大核 (Prime)"
    } else if lower.contains("a7")
        || lower.contains("performance")
        || lower.contains("gold")
        || max_mhz >= 2000
    {
        "性能核 (Big)"
    } else {
        "能效核 (Little)"
    }
}

fn format_ghz(mhz: u32) -> String {
    if mhz == 0 {
        "--".to_string()
    } else {
        format!("{:.2} GHz", f64::from(mhz) / 1000.0)
    }
}

pub fn detect_hardware_info(battery_design_mah: u32) -> StaticHardwareInfo {
    let props = read_prop_map();

    let mut info = StaticHardwareInfo {
        brand: "Android".to_string(),
        model: "Device".to_string(),
        market_name: "Android Device".to_string(),
        android_version: if cfg!(target_os = "android") {
            "Android".to_string()
        } else {
            format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
        },
        kernel_version: "Linux".to_string(),
        selinux: read_selinux_status(),
        soc_vendor: "Generic".to_string(),
        soc_model: "ARM64 Processor".to_string(),
        process_nm: 0,
        total_cpu_cores: std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(8),
        gpu_model: "Integrated GPU".to_string(),
        battery_design_mah,
        detection_source: "sysfs_generic".to_string(),
        clusters: Vec::new(),
    };

    if let Some(v) = props
        .get("ro.product.brand")
        .or_else(|| props.get("ro.product.manufacturer"))
    {
        info.brand = capitalize_first(v);
    }
    if let Some(v) = props.get("ro.product.model") {
        info.model = v.clone();
    }
    if let Some(v) = props
        .get("ro.product.marketname")
        .or_else(|| props.get("ro.vendor.marketname"))
    {
        info.market_name = v.clone();
    } else if info.brand != "Android" && info.model != "Device" {
        info.market_name = format!("{} {}", info.brand, info.model);
    }

    if let Some(v) = props.get("ro.build.version.release") {
        info.android_version = format!("Android {v}");
    }
    if let Ok(osrel) = fs::read_to_string("/proc/sys/kernel/osrelease") {
        let trimmed = osrel.trim();
        if !trimmed.is_empty() {
            info.kernel_version = format!("Linux {trimmed}");
        }
    }

    // Collect SoC matching keywords
    let mut hardware_keys: Vec<String> = Vec::new();
    for key in [
        "ro.soc.model",
        "ro.board.platform",
        "ro.hardware",
        "ro.boot.hardware.sku",
    ] {
        if let Some(v) = props.get(key) {
            hardware_keys.push(v.clone());
        }
    }

    // Parse /proc/cpuinfo for ARM MIDR
    let mut cpu_part_map: HashMap<usize, String> = HashMap::new();
    if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") {
        let mut cur_cpu: usize = 0;
        let mut cur_imp = String::new();
        for line in cpuinfo.lines() {
            let trimmed = line.trim();
            if let Some((k, v)) = trimmed.split_once(':') {
                let k = k.trim();
                let v = v.trim();
                match k {
                    "processor" => {
                        if let Ok(n) = v.parse::<usize>() {
                            cur_cpu = n;
                        }
                    }
                    "CPU implementer" => cur_imp = v.to_string(),
                    "CPU part" => {
                        let decoded = soc_db::decode_arm_cpu_part(&cur_imp, v);
                        if !decoded.is_empty() {
                            cpu_part_map.insert(cur_cpu, decoded.to_string());
                        }
                    }
                    "Hardware" if !v.is_empty() => {
                        hardware_keys.push(v.to_string());
                    }
                    _ => {}
                }
            }
        }
    }

    // Scan /sys/devices/system/cpu/cpu[0-9]*
    let mut cpu_indices: Vec<usize> = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/devices/system/cpu") {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str()
                && let Some(num_str) = name.strip_prefix("cpu")
                && let Ok(idx) = num_str.parse::<usize>()
            {
                cpu_indices.push(idx);
            }
        }
    }
    cpu_indices.sort_unstable();
    if !cpu_indices.is_empty() {
        info.total_cpu_cores = cpu_indices.len() as u32;
    }

    // Aggregate clusters by (max_freq_mhz, core_model)
    let mut cluster_map: HashMap<(u32, String), usize> = HashMap::new();
    for cpu_idx in &cpu_indices {
        let freq_path = format!("/sys/devices/system/cpu/cpu{cpu_idx}/cpufreq/cpuinfo_max_freq");
        let max_mhz = fs::read_to_string(&freq_path)
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .map(|khz| khz / 1000)
            .unwrap_or(0);

        let raw_model = cpu_part_map.get(cpu_idx).cloned().unwrap_or_default();
        let key = (max_mhz, raw_model.clone());

        if let Some(&pos) = cluster_map.get(&key) {
            info.clusters[pos].cores += 1;
            info.clusters[pos].cpus.push(*cpu_idx);
        } else {
            let model_name = if raw_model.is_empty() {
                if max_mhz >= 2800 {
                    "Prime Core".to_string()
                } else if max_mhz >= 2000 {
                    "Performance Core".to_string()
                } else {
                    "Efficiency Core".to_string()
                }
            } else {
                raw_model
            };
            let short_name = soc_db::get_short_core_name(&model_name);
            let role = infer_cluster_role(&model_name, max_mhz).to_string();
            let cluster_id = info.clusters.len() + 1;
            let pos = info.clusters.len();
            info.clusters.push(DetectedCluster {
                cluster_id,
                cores: 1,
                microarch: model_name.clone(),
                core_model: model_name,
                short_name,
                role,
                max_freq_ghz: format_ghz(max_mhz),
                max_freq_mhz: max_mhz,
                usage: 0,
                usage_percent: 0,
                cpus: vec![*cpu_idx],
            });
            cluster_map.insert(key, pos);
        }
    }

    // Match static SoC database
    if let Some(soc) = soc_db::match_soc_database(&hardware_keys) {
        info.soc_vendor = soc.vendor.to_string();
        info.soc_model = soc.model.to_string();
        info.process_nm = soc.process_nm;
        info.gpu_model = soc.gpu_model.to_string();
        info.detection_source = "soc_database".to_string();

        if soc.clusters.len() == info.clusters.len() {
            for (idx, cluster) in info.clusters.iter_mut().enumerate() {
                if matches!(
                    cluster.core_model.as_str(),
                    "Prime Core" | "Performance Core" | "Efficiency Core"
                ) {
                    cluster.core_model = soc.clusters[idx].model.to_string();
                    cluster.microarch = soc.clusters[idx].model.to_string();
                    cluster.short_name = soc.clusters[idx].short_name.to_string();
                    cluster.role =
                        infer_cluster_role(&cluster.core_model, soc.clusters[idx].max_mhz)
                            .to_string();
                }
                if cluster.max_freq_mhz == 0 && soc.clusters[idx].max_mhz > 0 {
                    cluster.max_freq_mhz = soc.clusters[idx].max_mhz;
                    cluster.max_freq_ghz = format_ghz(soc.clusters[idx].max_mhz);
                }
            }
        }
    } else if let Some(first_key) = hardware_keys.first() {
        info.soc_model = first_key.clone();
        let lower = first_key.to_ascii_lowercase();
        if lower.contains("sm") || lower.contains("qcom") || lower.contains("sdm") {
            info.soc_vendor = "Qualcomm".to_string();
        } else if lower.contains("mt") || lower.contains("dimensity") {
            info.soc_vendor = "MediaTek".to_string();
        }
        info.detection_source = "dynamic_topology".to_string();
    }

    // Live Adreno GPU model if available
    if Path::new("/sys/class/kgsl/kgsl-3d0/gpu_model").exists()
        && let Ok(gpu) = fs::read_to_string("/sys/class/kgsl/kgsl-3d0/gpu_model")
    {
        let trimmed = gpu.trim();
        if !trimmed.is_empty() {
            info.gpu_model = trimmed.to_string();
        }
    }

    info
}

pub fn calculate_cluster_usages(
    base_clusters: &[DetectedCluster],
    per_core_usage: &HashMap<usize, u32>,
) -> Vec<DetectedCluster> {
    base_clusters
        .iter()
        .map(|c| {
            let mut next = c.clone();
            if !next.cpus.is_empty() {
                let mut sum = 0u32;
                let mut valid = 0u32;
                for cpu_idx in &next.cpus {
                    if let Some(&u) = per_core_usage.get(cpu_idx) {
                        sum += u;
                        valid += 1;
                    }
                }
                if let Some(avg) = sum.checked_div(valid) {
                    next.usage = avg;
                    next.usage_percent = avg;
                }
            }
            next
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soc_database_matches_snapdragon() {
        let keys = vec!["SM8650".to_string()];
        let soc = soc_db::match_soc_database(&keys).expect("should match SM8650");
        assert_eq!(soc.model, "Snapdragon 8 Gen 3");
        assert_eq!(soc.vendor, "Qualcomm");
    }

    #[test]
    fn arm_midr_decoder_works() {
        assert_eq!(soc_db::decode_arm_cpu_part("0x41", "0xd44"), "Cortex-X1");
        assert_eq!(soc_db::decode_arm_cpu_part("41", "d05"), "Cortex-A55");
    }
}
