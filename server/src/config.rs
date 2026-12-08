use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomLink {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub desc: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TailscaleConfig {
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub magic_dns: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_links: Vec<CustomLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StarVpnConfig {
    #[serde(default)]
    pub ip: String,
    #[serde(default = "default_true")]
    pub auto_detect: bool,
    #[serde(default)]
    pub account: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for StarVpnConfig {
    fn default() -> Self {
        Self {
            ip: String::new(),
            auto_detect: true,
            account: String::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteAccessConfig {
    #[serde(default = "default_provider")]
    pub active_provider: String,
    #[serde(default)]
    pub starvpn: StarVpnConfig,
    #[serde(default)]
    pub tailscale: TailscaleConfig,
    #[serde(default = "default_custom_links")]
    pub custom_links: Vec<CustomLink>,
}

impl Default for RemoteAccessConfig {
    fn default() -> Self {
        Self {
            active_provider: default_provider(),
            starvpn: StarVpnConfig::default(),
            tailscale: TailscaleConfig::default(),
            custom_links: default_custom_links(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationConfig {
    #[serde(default = "default_nav_order")]
    pub order: Vec<String>,
    #[serde(default = "default_nav_visible")]
    pub visible: HashMap<String, bool>,
}

impl Default for NavigationConfig {
    fn default() -> Self {
        Self {
            order: default_nav_order(),
            visible: default_nav_visible(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServicesUiConfig {
    #[serde(default = "default_services_order")]
    pub order: Vec<String>,
    #[serde(default = "default_services_visible")]
    pub visible: HashMap<String, bool>,
}

impl Default for ServicesUiConfig {
    fn default() -> Self {
        Self {
            order: default_services_order(),
            visible: default_services_visible(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EmbeddingConfig {
    #[serde(default)]
    pub alist: bool,
    #[serde(default)]
    pub fsend: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub font_scale: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub motion: String,
    #[serde(default)]
    pub navigation: NavigationConfig,
    #[serde(default)]
    pub services: ServicesUiConfig,
    #[serde(default)]
    pub embedding: EmbeddingConfig,
    #[serde(default)]
    pub remote_access: RemoteAccessConfig,
    #[serde(default)]
    pub tailscale: TailscaleConfig,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            font_scale: "standard".to_string(),
            motion: "light".to_string(),
            navigation: NavigationConfig::default(),
            services: ServicesUiConfig::default(),
            embedding: EmbeddingConfig::default(),
            remote_access: RemoteAccessConfig::default(),
            tailscale: TailscaleConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FtpAuthConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_ftp_user")]
    pub username: String,
    #[serde(default)]
    pub password: String,
}

impl Default for FtpAuthConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            username: default_ftp_user(),
            password: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_app_name")]
    pub app_name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_ftp_port")]
    pub ftp_port: u16,
    #[serde(default = "default_ftp_pasv_min")]
    pub ftp_pasv_min: u16,
    #[serde(default = "default_ftp_pasv_max")]
    pub ftp_pasv_max: u16,
    #[serde(default)]
    pub ftp_auth: FtpAuthConfig,
    #[serde(default = "default_refresh")]
    pub refresh_seconds: u64,
    #[serde(default = "default_storage_path")]
    pub storage_path: String,
    #[serde(default = "default_iface")]
    pub network_interface: String,
    #[serde(default = "default_alist_port")]
    pub alist_port: u16,
    #[serde(default)]
    pub ui: UiConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            app_name: default_app_name(),
            version: default_version(),
            port: default_port(),
            ftp_port: default_ftp_port(),
            ftp_pasv_min: default_ftp_pasv_min(),
            ftp_pasv_max: default_ftp_pasv_max(),
            ftp_auth: FtpAuthConfig::default(),
            refresh_seconds: default_refresh(),
            storage_path: default_storage_path(),
            network_interface: default_iface(),
            alist_port: default_alist_port(),
            ui: UiConfig::default(),
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_provider() -> String {
    "starvpn".to_string()
}
fn default_theme() -> String {
    "dark".to_string()
}
fn default_app_name() -> String {
    "PocketNAS Pro".to_string()
}
fn default_version() -> String {
    APP_VERSION.to_string()
}
fn default_port() -> u16 {
    8080
}
fn default_ftp_port() -> u16 {
    2121
}
fn default_ftp_pasv_min() -> u16 {
    20000
}
fn default_ftp_pasv_max() -> u16 {
    20050
}
fn default_ftp_user() -> String {
    "pocketnas".to_string()
}
fn default_refresh() -> u64 {
    2
}
fn default_storage_path() -> String {
    "/data/media/0".to_string()
}
fn default_iface() -> String {
    "wlan0".to_string()
}
fn default_alist_port() -> u16 {
    5244
}

fn default_nav_order() -> Vec<String> {
    ["overview", "alist", "fsend", "remote", "settings"]
        .into_iter()
        .map(String::from)
        .collect()
}

fn default_nav_visible() -> HashMap<String, bool> {
    HashMap::from([
        ("overview".to_string(), true),
        ("alist".to_string(), true),
        ("fsend".to_string(), true),
        ("remote".to_string(), true),
        ("settings".to_string(), true),
    ])
}

fn default_services_order() -> Vec<String> {
    ["webdav", "alist", "ftp", "fsend", "smb"]
        .into_iter()
        .map(String::from)
        .collect()
}

fn default_services_visible() -> HashMap<String, bool> {
    HashMap::from([
        ("webdav".to_string(), true),
        ("alist".to_string(), true),
        ("ftp".to_string(), true),
        ("fsend".to_string(), true),
        ("smb".to_string(), false),
    ])
}

pub fn default_custom_links() -> Vec<CustomLink> {
    vec![
        CustomLink {
            id: "link_star_webdav".into(),
            name: "远程 WebDAV 挂载".into(),
            url: "http://{remote_ip}:5244/dav".into(),
            icon: "📁".into(),
            desc: "异地挂载网盘与播放媒体文件".into(),
        },
        CustomLink {
            id: "link_star_webui".into(),
            name: "远程 NAS 控制台".into(),
            url: "http://{remote_ip}:8080".into(),
            icon: "🌐".into(),
            desc: "异地查看设备状态与管理服务".into(),
        },
        CustomLink {
            id: "link_star_admin".into(),
            name: "星空组网管理后台".into(),
            url: "https://www.starvpn.cn/user/login.html".into(),
            icon: "✨".into(),
            desc: "管理星空组网成员账号与虚拟网络".into(),
        },
    ]
}

pub fn load_config(base_dir: &Path, explicit_path: Option<&Path>) -> (Config, Option<PathBuf>) {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = explicit_path {
        candidates.push(p.to_path_buf());
    }
    candidates.extend([
        base_dir.join("config/config.json"),
        cwd.join("config/config.json"),
        base_dir.join("../config/config.json"),
        cwd.join("../config/config.json"),
        base_dir.join("config.json"),
        cwd.join("config.json"),
        PathBuf::from("/data/adb/modules/pocket_nas/config/config.json"),
        PathBuf::from("/data/local/tmp/nas/config/config.json"),
    ]);

    let mut cfg = Config::default();
    let mut resolved: Option<PathBuf> = None;

    for cand in candidates {
        if cand.is_file() {
            if let Ok(content) = fs::read_to_string(&cand) {
                if let Ok(parsed) = serde_json::from_str::<Config>(&content) {
                    cfg = parsed;
                    resolved = Some(cand);
                    break;
                }
            }
        }
    }

    normalize_config(&mut cfg);
    (cfg, resolved)
}

fn normalize_config(cfg: &mut Config) {
    cfg.version = APP_VERSION.to_string();
    if cfg.refresh_seconds == 0 {
        cfg.refresh_seconds = 2;
    }
    if cfg.ftp_pasv_min == 0 || cfg.ftp_pasv_max < cfg.ftp_pasv_min {
        cfg.ftp_pasv_min = default_ftp_pasv_min();
        cfg.ftp_pasv_max = default_ftp_pasv_max();
    }
    if cfg.ui.remote_access.active_provider.is_empty() {
        cfg.ui.remote_access.active_provider = default_provider();
    }
    if cfg.ui.remote_access.custom_links.is_empty() {
        if !cfg.ui.tailscale.custom_links.is_empty() {
            cfg.ui.remote_access.custom_links = cfg.ui.tailscale.custom_links.clone();
        } else {
            cfg.ui.remote_access.custom_links = default_custom_links();
        }
    }
    if cfg.ui.remote_access.tailscale.ip.is_empty() && !cfg.ui.tailscale.ip.is_empty() {
        cfg.ui.remote_access.tailscale.ip = cfg.ui.tailscale.ip.clone();
    }
    if cfg.ui.navigation.order.is_empty() {
        cfg.ui.navigation = NavigationConfig::default();
    }
    if cfg.ui.services.order.is_empty() {
        cfg.ui.services = ServicesUiConfig::default();
    }

    if !Path::new(&cfg.storage_path).exists() {
        for fallback in ["/storage/emulated/0", "/sdcard", "."] {
            if Path::new(fallback).exists() {
                cfg.storage_path = fallback.to_string();
                break;
            }
        }
    }
}

pub fn save_config_atomic(cfg: &Config, path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_string_pretty(cfg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        let cfg = Config::default();
        assert_eq!(cfg.port, 8080);
        assert_eq!(cfg.ftp_port, 2121);
        assert_eq!(cfg.ftp_pasv_min, 20000);
        assert_eq!(cfg.ftp_pasv_max, 20050);
        assert_eq!(cfg.ui.services.visible.get("smb"), Some(&false));
        assert_eq!(cfg.ui.navigation.order.len(), 5);
    }

    #[test]
    fn atomic_save_and_reload_roundtrip() {
        let dir = std::env::temp_dir().join(format!("pocketnas_cfg_test_{}", std::process::id()));
        let cfg_path = dir.join("config.json");
        let mut cfg = Config::default();
        cfg.ui.services.visible.insert("smb".into(), true);
        cfg.ui.remote_access.starvpn.ip = "192.168.188.9".into();

        save_config_atomic(&cfg, &cfg_path).expect("save config");
        let (loaded, resolved) = load_config(&dir, Some(&cfg_path));
        assert!(resolved.is_some());
        assert_eq!(loaded.ui.services.visible.get("smb"), Some(&true));
        assert_eq!(loaded.ui.remote_access.starvpn.ip, "192.168.188.9");
        let _ = fs::remove_dir_all(&dir);
    }
}
