//! Smart Battery Charge Limiter (防鼓包智能充电保护 + 高温停充).
//!
//! Probes writable Android kernel power_supply control nodes once at startup and
//! enforces stop/resume battery level & temperature thresholds automatically.

use crate::config::ChargeLimitConfig;
use serde::Serialize;
use std::fs::{self, OpenOptions};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseReason {
    None,
    Level,
    Thermal,
}

impl PauseReason {
    fn as_str(self) -> &'static str {
        match self {
            PauseReason::None => "none",
            PauseReason::Level => "level",
            PauseReason::Thermal => "thermal",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ChargeLimitStatus {
    pub supported: bool,
    pub enabled: bool,
    pub stop_percent: u8,
    pub resume_percent: u8,
    pub max_temp_c: u8,
    pub resume_temp_c: u8,
    pub battery_temp_c: Option<i32>,
    pub pause_reason: String, // "none" | "level" | "thermal"
    pub control_node: String,
    pub state: String, // "disabled" | "charging_allowed" | "charging_paused" | "unsupported"
}

pub struct ChargeLimiter {
    node: Option<ChargeControlNode>,
    cfg: RwLock<ChargeLimitConfig>,
    pause_reason: RwLock<PauseReason>,
    last_temp_c: RwLock<Option<i32>>,
}

impl ChargeLimiter {
    pub fn start(initial: ChargeLimitConfig) -> Arc<Self> {
        let node = discover_charge_node();
        let limiter = Arc::new(Self {
            node,
            cfg: RwLock::new(initial),
            pause_reason: RwLock::new(PauseReason::None),
            last_temp_c: RwLock::new(None),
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

    /// Re-enables charging cleanly when the daemon shuts down or restarts.
    pub async fn restore_on_shutdown(&self) {
        let Some(ref node) = self.node else {
            return;
        };
        let mut reason = self.pause_reason.write().await;
        if *reason != PauseReason::None {
            let _ = fs::write(&node.path, node.allow_val);
            *reason = PauseReason::None;
        }
    }

    pub async fn status(&self) -> ChargeLimitStatus {
        let cfg = self.cfg.read().await.clone();
        let reason = *self.pause_reason.read().await;
        let battery_temp_c = *self.last_temp_c.read().await;
        match &self.node {
            None => ChargeLimitStatus {
                supported: false,
                enabled: cfg.enabled,
                stop_percent: cfg.stop_percent,
                resume_percent: cfg.resume_percent,
                max_temp_c: cfg.max_temp_c,
                resume_temp_c: cfg.resume_temp_c,
                battery_temp_c,
                pause_reason: "none".into(),
                control_node: "未检测到可写内核充电控制节点".into(),
                state: "unsupported".into(),
            },
            Some(n) => ChargeLimitStatus {
                supported: true,
                enabled: cfg.enabled,
                stop_percent: cfg.stop_percent,
                resume_percent: cfg.resume_percent,
                max_temp_c: cfg.max_temp_c,
                resume_temp_c: cfg.resume_temp_c,
                battery_temp_c,
                pause_reason: reason.as_str().into(),
                control_node: n.path.to_string_lossy().into_owned(),
                state: if !cfg.enabled {
                    "disabled".into()
                } else if reason != PauseReason::None {
                    "charging_paused".into()
                } else {
                    "charging_allowed".into()
                },
            },
        }
    }

    async fn enforce_once(&self) {
        let temp_c = read_battery_temp_c();
        *self.last_temp_c.write().await = temp_c;

        let Some(ref node) = self.node else {
            return;
        };
        let cfg = self.cfg.read().await.clone();

        if !cfg.enabled {
            let mut reason = self.pause_reason.write().await;
            if *reason != PauseReason::None {
                let _ = fs::write(&node.path, node.allow_val);
                *reason = PauseReason::None;
            }
            return;
        }

        let level = read_battery_level();
        let mut reason = self.pause_reason.write().await;
        let next = evaluate_policy(*reason, &cfg, level, temp_c);

        if next != *reason {
            let target_val = if next == PauseReason::None {
                node.allow_val
            } else {
                node.pause_val
            };
            if fs::write(&node.path, target_val).is_ok() {
                *reason = next;
            }
        } else if *reason != PauseReason::None {
            // Re-enforce pause if Android's own charger daemon reset the sysfs node externally
            if let Ok(cur) = fs::read_to_string(&node.path)
                && cur.trim() == node.allow_val
            {
                let _ = fs::write(&node.path, node.pause_val);
            }
        }
    }
}

/// Pure hysteresis decision function for both battery level and thermal protection.
pub fn evaluate_policy(
    current: PauseReason,
    cfg: &ChargeLimitConfig,
    level: Option<u8>,
    temp_c: Option<i32>,
) -> PauseReason {
    if !cfg.enabled {
        return PauseReason::None;
    }

    // 1. Thermal protection takes highest priority (prevents battery swelling!)
    if cfg.max_temp_c > 0
        && let Some(t) = temp_c
    {
        if t >= i32::from(cfg.max_temp_c) {
            return PauseReason::Thermal;
        }
        if current == PauseReason::Thermal && t > i32::from(cfg.resume_temp_c) {
            return PauseReason::Thermal;
        }
    }

    // 2. Battery level hysteresis
    if let Some(lvl) = level {
        if lvl >= cfg.stop_percent {
            return PauseReason::Level;
        }
        if current == PauseReason::Level && lvl > cfg.resume_percent {
            return PauseReason::Level;
        }
    }

    PauseReason::None
}

fn discover_charge_node() -> Option<ChargeControlNode> {
    let candidates: &[(&str, &str, &str)] = &[
        ("/sys/class/power_supply/battery/charging_enabled", "1", "0"),
        ("/sys/class/power_supply/battery/input_suspend", "0", "1"),
        ("/sys/class/power_supply/battery/battery_charging_enabled", "1", "0"),
        ("/sys/class/power_supply/battery/charge_disable", "0", "1"),
        ("/sys/class/power_supply/battery/op_disable_charge", "0", "1"),
        ("/sys/class/power_supply/battery/batt_slate_mode", "0", "1"),
        ("/sys/class/power_supply/battery/store_mode", "0", "1"),
        ("/sys/class/power_supply/battery/mmi_charging_enable", "1", "0"),
        ("/sys/class/power_supply/battery/stop_charging_enable", "0", "1"),
        ("/sys/class/power_supply/battery/charger_control", "1", "0"),
        ("/sys/class/power_supply/usb/input_suspend", "0", "1"),
    ];

    for &(path, allow_val, pause_val) in candidates {
        let pb = PathBuf::from(path);
        if pb.is_file() && OpenOptions::new().write(true).open(&pb).is_ok() {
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
        if let Ok(raw) = fs::read_to_string(p)
            && let Ok(v) = raw.trim().parse::<u8>()
        {
            return Some(v.min(100));
        }
    }
    None
}

fn read_battery_temp_c() -> Option<i32> {
    for p in [
        "/sys/class/power_supply/battery/temp",
        "/sys/class/power_supply/bms/temp",
        "/sys/class/power_supply/battery/batt_temp",
    ] {
        if let Ok(raw) = fs::read_to_string(p)
            && let Ok(v) = raw.trim().parse::<i32>()
            && v > 0
        {
            let c = if v > 1000 {
                v / 1000
            } else if v > 100 {
                v / 10
            } else {
                v
            };
            if (0..100).contains(&c) {
                return Some(c);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_and_thermal_hysteresis_work_correctly() {
        let cfg = ChargeLimitConfig {
            enabled: true,
            stop_percent: 80,
            resume_percent: 50,
            max_temp_c: 42,
            resume_temp_c: 36,
        };

        // Normal charging below thresholds
        assert_eq!(
            evaluate_policy(PauseReason::None, &cfg, Some(65), Some(34)),
            PauseReason::None
        );

        // Hits stop_percent -> pauses for Level
        assert_eq!(
            evaluate_policy(PauseReason::None, &cfg, Some(80), Some(34)),
            PauseReason::Level
        );
        // Stays paused at 65% (between 50 and 80)
        assert_eq!(
            evaluate_policy(PauseReason::Level, &cfg, Some(65), Some(34)),
            PauseReason::Level
        );
        // Resumes at 50%
        assert_eq!(
            evaluate_policy(PauseReason::Level, &cfg, Some(50), Some(34)),
            PauseReason::None
        );

        // Overheating at 42°C pauses even at 40% battery!
        assert_eq!(
            evaluate_policy(PauseReason::None, &cfg, Some(40), Some(42)),
            PauseReason::Thermal
        );
        // Stays paused while cooling at 38°C (> 36°C)
        assert_eq!(
            evaluate_policy(PauseReason::Thermal, &cfg, Some(40), Some(38)),
            PauseReason::Thermal
        );
        // Resumes once cooled to 36°C
        assert_eq!(
            evaluate_policy(PauseReason::Thermal, &cfg, Some(40), Some(36)),
            PauseReason::None
        );
        // If cooled to 36°C while at 82%, transitions smoothly to Level pause
        assert_eq!(
            evaluate_policy(PauseReason::Thermal, &cfg, Some(82), Some(36)),
            PauseReason::Level
        );
    }
}
