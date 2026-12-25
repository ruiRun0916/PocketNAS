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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub services: ServicesUiConfig,
    #[serde(default)]
    pub remote_access: RemoteAccessConfig,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            services: ServicesUiConfig::default(),
            remote_access: RemoteAccessConfig::default(),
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
    #[serde(default)]
    pub read_only: bool,
}

impl Default for FtpAuthConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            username: default_ftp_user(),
            password: String::new(),
            read_only: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChargeLimitConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_stop_pct")]
    pub stop_percent: u8,
    #[serde(default = "default_resume_pct")]
    pub resume_percent: u8,
    /// Battery temperature (°C) to pause charging for anti-swelling thermal guard (0 = disabled).
    #[serde(default = "default_max_temp_c")]
    pub max_temp_c: u8,
    /// Battery temperature (°C) to resume charging after a thermal pause.
    #[serde(default = "default_resume_temp_c")]
    pub resume_temp_c: u8,
}

impl Default for ChargeLimitConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            stop_percent: default_stop_pct(),
            resume_percent: default_resume_pct(),
            max_temp_c: default_max_temp_c(),
            resume_temp_c: default_resume_temp_c(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigBackup {
    #[serde(default)]
    pub version: String,
    #[serde(default = "default_refresh")]
    pub refresh_seconds: u64,
    #[serde(default)]
    pub charge_limit: ChargeLimitConfig,
    #[serde(default)]
    pub openlist: OpenListConfig,
    #[serde(default)]
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebAuthConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenListConfig {
    #[serde(default = "default_true")]
    pub auto_start: bool,
    #[serde(default)]
    pub mirror_prefix: String,
}

impl Default for OpenListConfig {
    fn default() -> Self {
        Self {
            auto_start: true,
            mirror_prefix: String::new(),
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
    #[serde(default)]
    pub charge_limit: ChargeLimitConfig,
    #[serde(default)]
    pub web_auth: WebAuthConfig,
    #[serde(default)]
    pub openlist: OpenListConfig,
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
            charge_limit: ChargeLimitConfig::default(),
            web_auth: WebAuthConfig::default(),
            openlist: OpenListConfig::default(),
            refresh_seconds: default_refresh(),
            storage_path: default_storage_path(),
            network_interface: default_iface(),
            alist_port: default_alist_port(),
            ui: UiConfig::default(),
        }
    }
}

/// Sanitized config view returned by GET /api/config (never exposes plaintext passwords).
#[derive(Debug, Clone, Serialize)]
pub struct PublicFtpAuth {
    pub enabled: bool,
    pub username: String,
    pub password_set: bool,
    pub read_only: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicWebAuth {
    pub enabled: bool,
    pub password_set: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicConfig {
    pub app_name: String,
    pub version: String,
    pub port: u16,
    pub ftp_port: u16,
    pub ftp_pasv_min: u16,
    pub ftp_pasv_max: u16,
    pub ftp_auth: PublicFtpAuth,
    pub charge_limit: ChargeLimitConfig,
    pub web_auth: PublicWebAuth,
    pub openlist: OpenListConfig,
    pub refresh_seconds: u64,
    pub storage_path: String,
    pub network_interface: String,
    pub alist_port: u16,
    pub ui: UiConfig,
}

impl Config {
    pub fn to_public(&self) -> PublicConfig {
        PublicConfig {
            app_name: self.app_name.clone(),
            version: self.version.clone(),
            port: self.port,
            ftp_port: self.ftp_port,
            ftp_pasv_min: self.ftp_pasv_min,
            ftp_pasv_max: self.ftp_pasv_max,
            ftp_auth: PublicFtpAuth {
                enabled: self.ftp_auth.enabled,
                username: self.ftp_auth.username.clone(),
                password_set: !self.ftp_auth.password.is_empty(),
                read_only: self.ftp_auth.read_only,
            },
            charge_limit: self.charge_limit.clone(),
            web_auth: PublicWebAuth {
                enabled: self.web_auth.enabled,
                password_set: !self.web_auth.password.is_empty(),
            },
            openlist: self.openlist.clone(),
            refresh_seconds: self.refresh_seconds,
            storage_path: self.storage_path.clone(),
            network_interface: self.network_interface.clone(),
            alist_port: self.alist_port,
            ui: self.ui.clone(),
        }
    }

    pub fn to_backup(&self) -> ConfigBackup {
        ConfigBackup {
            version: self.version.clone(),
            refresh_seconds: self.refresh_seconds,
            charge_limit: self.charge_limit.clone(),
            openlist: self.openlist.clone(),
            ui: self.ui.clone(),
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
fn default_stop_pct() -> u8 {
    80
}
fn default_resume_pct() -> u8 {
    50
}
fn default_max_temp_c() -> u8 {
    42
}
fn default_resume_temp_c() -> u8 {
    36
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
            icon: "folder".into(),
            desc: "异地挂载网盘与播放媒体文件".into(),
        },
        CustomLink {
            id: "link_star_webui".into(),
            name: "远程 NAS 控制台".into(),
            url: "http://{remote_ip}:8080".into(),
            icon: "globe".into(),
            desc: "异地查看设备状态与管理服务".into(),
        },
        CustomLink {
            id: "link_star_admin".into(),
            name: "星空组网管理后台".into(),
            url: "https://www.starvpn.cn/user/login.html".into(),
            icon: "network".into(),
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
        if cand.is_file()
            && let Ok(content) = fs::read_to_string(&cand)
            && let Ok(parsed) = serde_json::from_str::<Config>(&content)
        {
            cfg = parsed;
            resolved = Some(cand);
            break;
        }
    }

    normalize_config(&mut cfg);
    (cfg, resolved)
}

pub fn normalize_charge_limit(cl: &mut ChargeLimitConfig) {
    cl.stop_percent = cl.stop_percent.clamp(50, 95);
    cl.resume_percent = cl.resume_percent.clamp(20, cl.stop_percent.saturating_sub(5));
    if cl.max_temp_c > 0 {
        cl.max_temp_c = cl.max_temp_c.clamp(35, 55);
        cl.resume_temp_c = cl.resume_temp_c.clamp(25, cl.max_temp_c.saturating_sub(3));
    }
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
    normalize_charge_limit(&mut cfg.charge_limit);

    if cfg.ui.remote_access.active_provider.is_empty() {
        cfg.ui.remote_access.active_provider = default_provider();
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
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_and_public_masking() {
        let mut cfg = Config::default();
        cfg.ftp_auth.enabled = true;
        cfg.ftp_auth.password = "supersecret".into();
        cfg.web_auth.enabled = true;
        cfg.web_auth.password = "123456".into();

        let pub_cfg = cfg.to_public();
        assert!(pub_cfg.ftp_auth.password_set);
        assert!(pub_cfg.web_auth.password_set);
        let json = serde_json::to_string(&pub_cfg).unwrap();
        assert!(!json.contains("supersecret"));
        assert!(!json.contains("123456"));
    }

    #[test]
    fn atomic_save_and_reload_preserves_empty_custom_links() {
        let dir = std::env::temp_dir().join(format!("pocketnas_cfg_test_{}", std::process::id()));
        let cfg_path = dir.join("config.json");
        let mut cfg = Config::default();
        cfg.ftp_auth.read_only = true;
        cfg.charge_limit.enabled = true;
        cfg.charge_limit.stop_percent = 80;
        cfg.charge_limit.resume_percent = 50;
        cfg.charge_limit.max_temp_c = 41;
        cfg.charge_limit.resume_temp_c = 35;
        cfg.ui.remote_access.custom_links.clear();

        save_config_atomic(&cfg, &cfg_path).expect("save config");
        let (loaded, resolved) = load_config(&dir, Some(&cfg_path));
        assert!(resolved.is_some());
        assert!(loaded.ftp_auth.read_only);
        assert!(loaded.charge_limit.enabled);
        assert_eq!(loaded.charge_limit.stop_percent, 80);
        assert_eq!(loaded.charge_limit.max_temp_c, 41);
        assert_eq!(loaded.charge_limit.resume_temp_c, 35);
        assert!(loaded.ui.remote_access.custom_links.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
