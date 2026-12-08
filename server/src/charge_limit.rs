//! Smart Battery Charge Limiter (防鼓包智能充电保护).
//!
//! Probes standard Android kernel power_supply control nodes once at startup and
//! enforces stop/resume battery thresholds automatically in the background.

use crate::config::ChargeLimitConfig;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{Duration, sleep};

#[derive(Debug, Clone)]
struct ChargeControlNode {
    path: PathBuf,
    allow_val: &'static str,
    pause_val: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChargeLimitStatus {
    pub supported: bool,
    pub enabled: bool,
    pub stop_percent: u8,
    pub resume_percent: u8,
    pub control_node: String,
    pub state: String, // "disabled" | "charging_allowed" | "charging_paused" | "unsupported"
}

pub struct ChargeLimiter {
    node: Option<ChargeControlNode>,
    cfg: RwLock<ChargeLimitConfig>,
    paused: RwLock<bool>,
}

impl ChargeLimiter {
    pub fn start(initial: ChargeLimitConfig) -> Arc<Self> {
        let node = discover_charge_node();
        let limiter = Arc::new(Self {
            node,
            cfg: RwLock::new(initial),
            paused: RwLock::new(false),
        });

        let bg = Arc::clone(&limiter);
        tokio::spawn(async move {
            loop {
                bg.enforce_once().await;
                sleep(Duration::from_secs(30)).await;
            }
        });

        limiter
    }

    pub async fn update_config(&self, next: ChargeLimitConfig) {
        {
            let mut guard = self.cfg.write().await;
            *guard = next;
        }
        self.enforce_once().await;
    }

    pub async fn status(&self) -> ChargeLimitStatus {
        let cfg = self.cfg.read().await.clone();
        let paused = *self.paused.read().await;
        match &self.node {
            None => ChargeLimitStatus {
                supported: false,
                enabled: cfg.enabled,
                stop_percent: cfg.stop_percent,
                resume_percent: cfg.resume_percent,
                control_node: "未检测到可控内核充电节点".into(),
                state: "unsupported".into(),
            },
            Some(n) => ChargeLimitStatus {
                supported: true,
                enabled: cfg.enabled,
                stop_percent: cfg.stop_percent,
                resume_percent: cfg.resume_percent,
                control_node: n.path.to_string_lossy().into_owned(),
                state: if !cfg.enabled {
                    "disabled".into()
                } else if paused {
                    "charging_paused".into()
                } else {
                    "charging_allowed".into()
                },
            },
        }
    }

    async fn enforce_once(&self) {
        let Some(ref node) = self.node else {
            return;
        };
        let cfg = self.cfg.read().await.clone();

        if !cfg.enabled {
            let mut paused = self.paused.write().await;
            if *paused {
                let _ = fs::write(&node.path, node.allow_val);
                *paused = false;
            }
            return;
        }

        let Some(level) = read_battery_level() else {
            return;
        };

        let mut paused = self.paused.write().await;
        if level >= cfg.stop_percent && !*paused {
            if fs::write(&node.path, node.pause_val).is_ok() {
                *paused = true;
            }
        } else if level <= cfg.resume_percent && *paused {
            if fs::write(&node.path, node.allow_val).is_ok() {
                *paused = false;
            }
        }
    }
}

fn discover_charge_node() -> Option<ChargeControlNode> {
    let candidates: &[(&str, &str, &str)] = &[
        ("/sys/class/power_supply/battery/charging_enabled", "1", "0"),
        ("/sys/class/power_supply/battery/input_suspend", "0", "1"),
        ("/sys/class/power_supply/battery/battery_charging_enabled", "1", "0"),
        ("/sys/class/power_supply/battery/store_mode", "0", "1"),
        ("/sys/class/power_supply/usb/input_suspend", "0", "1"),
    ];

    for &(path, allow_val, pause_val) in candidates {
        let pb = PathBuf::from(path);
        if pb.is_file() {
            return Some(ChargeControlNode {
                path: pb,
                allow_val,
                pause_val,
            });
        }
    }
    None
}

fn read_battery_level() -> Option<u8> {
    for p in [
        "/sys/class/power_supply/battery/capacity",
        "/sys/class/power_supply/bms/capacity",
    ] {
        if let Ok(raw) = fs::read_to_string(p) {
            if let Ok(v) = raw.trim().parse::<u8>() {
                return Some(v.min(100));
            }
        }
    }
    None
}
