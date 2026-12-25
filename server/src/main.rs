mod api;
mod battery;
mod charge_limit;
mod config;
mod crypto;
mod files;
mod ftp;
mod hardware;
mod openlist;
mod services;
mod storage;
mod telemetry;

use api::{AppState, ClipboardData, LoginGuard};
use battery::BatteryProvider;
use charge_limit::ChargeLimiter;
use config::{APP_VERSION, load_config};
use ftp::FtpServerConfig;
use openlist::OpenListManager;
use services::ServiceMonitor;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Arc;
use storage::StorageScanner;
use telemetry::{TelemetryEngine, TelemetryParams};
use tokio::net::TcpListener;
use tokio::sync::RwLock;

struct CliArgs {
    port: Option<u16>,
    refresh: Option<u64>,
    config: Option<PathBuf>,
    web_dir: Option<PathBuf>,
}

fn parse_args() -> CliArgs {
    let mut args = std::env::args().skip(1);
    let mut cli = CliArgs {
        port: None,
        refresh: None,
        config: None,
        web_dir: None,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" | "-port" => {
                if let Some(v) = args.next() {
                    cli.port = v.parse().ok();
                }
            }
            "--refresh" | "-refresh" => {
                if let Some(v) = args.next() {
                    cli.refresh = v.parse().ok();
                }
            }
            "--config" | "-config" => {
                if let Some(v) = args.next() {
                    cli.config = Some(PathBuf::from(v));
                }
            }
            "--web-dir" => {
                if let Some(v) = args.next() {
                    cli.web_dir = Some(PathBuf::from(v));
                }
            }
            "--version" | "-V" => {
                println!("PocketNAS Pro {APP_VERSION} (Rust Zero-GC Edition)");
                std::process::exit(0);
            }
            _ => {}
        }
    }
    cli
}

fn executable_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    let cli = parse_args();
    let base_dir = executable_dir();

    let (mut cfg, resolved_cfg_path) = load_config(&base_dir, cli.config.as_deref());
    if let Some(p) = cli.port {
        cfg.port = p;
    }
    if let Some(r) = cli.refresh {
        cfg.refresh_seconds = r;
    }

    let config_dir = resolved_cfg_path
        .as_ref()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| {
            let direct = base_dir.join("config");
            if direct.is_dir() {
                direct
            } else {
                base_dir.join("../config")
            }
        });

    let config_path = resolved_cfg_path.unwrap_or_else(|| config_dir.join("config.json"));

    // Auto-migrate legacy plaintext passwords on disk to salted SHA-256 hashes (0600 permissions)
    let mut migrated_secrets = false;
    if !cfg.web_auth.password.is_empty() && !crypto::is_hashed(&cfg.web_auth.password) {
        cfg.web_auth.password = crypto::hash_password(&cfg.web_auth.password);
        migrated_secrets = true;
    }
    if !cfg.ftp_auth.password.is_empty() && !crypto::is_hashed(&cfg.ftp_auth.password) {
        cfg.ftp_auth.password = crypto::hash_password(&cfg.ftp_auth.password);
        migrated_secrets = true;
    }
    if migrated_secrets {
        let _ = config::save_config_atomic(&cfg, &config_path);
    }

    let module_root = config_dir
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| base_dir.clone());
    let log_path = module_root.join("logs/service.log");

    let pid_dir = module_root.join("data");
    let _ = std::fs::create_dir_all(&pid_dir);
    let _ = std::fs::write(pid_dir.join("pocket_nas.pid"), std::process::id().to_string());

    let battery_provider = BatteryProvider::new();
    let hw_info = Arc::new(hardware::detect_hardware_info(
        battery_provider.design_capacity_mah(),
    ));

    let storage_path = PathBuf::from(&cfg.storage_path);
    let storage_scanner = StorageScanner::new(storage_path.clone());
    let service_monitor = ServiceMonitor::new(&config_dir);
    let charge_limiter = ChargeLimiter::start(cfg.charge_limit.clone());
    let openlist_mgr = OpenListManager::new(
        module_root.clone(),
        cfg.alist_port,
        cfg.openlist.clone(),
    );

    let port = cfg.port;
    let ftp_port = cfg.ftp_port;
    let ftp_pasv_min = cfg.ftp_pasv_min;
    let ftp_pasv_max = cfg.ftp_pasv_max;
    let ftp_auth_live = Arc::new(RwLock::new(cfg.ftp_auth.clone()));
    let ftp_auth_gen = Arc::new(AtomicU64::new(1));
    let refresh_seconds = cfg.refresh_seconds;

    let shared_config = Arc::new(RwLock::new(cfg));

    let telemetry = TelemetryEngine::start(TelemetryParams {
        hw: Arc::clone(&hw_info),
        config: Arc::clone(&shared_config),
        storage_scanner: Arc::clone(&storage_scanner),
        service_monitor: Arc::clone(&service_monitor),
        charge_limiter: Arc::clone(&charge_limiter),
        battery: battery_provider,
        storage_path: storage_path.clone(),
        refresh_seconds,
    });

    ftp::spawn_ftp_server(FtpServerConfig {
        port: ftp_port,
        pasv_min: ftp_pasv_min,
        pasv_max: ftp_pasv_max,
        root_dir: storage_path.clone(),
        auth: Arc::clone(&ftp_auth_live),
        auth_generation: Arc::clone(&ftp_auth_gen),
    });

    let openlist_shutdown = Arc::clone(&openlist_mgr);
    let charge_shutdown = Arc::clone(&charge_limiter);

    let app_state = Arc::new(AppState {
        hardware: hw_info,
        config: shared_config,
        config_path: config_path.clone(),
        log_path,
        storage_root: storage_path.clone(),
        ftp_auth_live,
        ftp_auth_gen,
        charge_limiter,
        openlist: openlist_mgr,
        telemetry,
        storage: storage_scanner,
        services: service_monitor,
        clipboard: Arc::new(RwLock::new(ClipboardData::default())),
        auth_tokens: Arc::new(RwLock::new(VecDeque::new())),
        login_guard: Arc::new(RwLock::new(LoginGuard::default())),
        external_web_dir: cli.web_dir,
        speedtest_busy: Arc::new(AtomicBool::new(false)),
    });

    let router = api::build_router(app_state);

    println!("=========================================================");
    println!(" [PocketNAS Pro {APP_VERSION}] Rust 极简低功耗守护进程就绪");
    println!(" - 运行引擎: Rust Zero-GC Async + Adaptive Eco Polling");
    println!(" - 配置文件: {}", config_path.display());
    println!(" - Web 面板: http://0.0.0.0:{port} (前端资产已编译内嵌)");
    println!(
        " - FTP 服务: ftp://0.0.0.0:{ftp_port} (被动端口: {ftp_pasv_min}-{ftp_pasv_max}, 根目录: {})",
        storage_path.display()
    );
    println!(" - 异地组网: 星空组网 (StarVPN) + Tailscale 双栈就绪");
    println!("=========================================================");

    let listener = match TcpListener::bind(("0.0.0.0", port)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("[PocketNAS Pro 错误] Web 端口 {port} 监听失败: {e}");
            std::process::exit(1);
        }
    };

    let serve_res = axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await;

    let _ = openlist_shutdown.stop().await;
    charge_shutdown.restore_on_shutdown().await;

    if let Err(e) = serve_res {
        eprintln!("[PocketNAS Pro 错误] HTTP 服务异常退出: {e}");
        std::process::exit(1);
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
