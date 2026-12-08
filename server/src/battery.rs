use serde::Serialize;
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
pub struct BatteryHealthInfo {
    pub available: bool,
    pub level: String,
    pub health_percent: String,
    pub design_capacity_mah: u32,
    pub health_capacity_mah: u32,
    pub design_energy_wh: f64,
    pub health_energy_wh: f64,
    pub cycle_count: String,
    pub charging: bool,
    pub charging_status_text: String,
    pub charging_power: String,
    pub power: String,
    pub voltage: String,
    pub current: String,
    pub temperature: String,
    pub estimated_endurance: String,
    pub nominal_voltage: f64,
    pub data_source: String,
}

impl Default for BatteryHealthInfo {
    fn default() -> Self {
        Self {
            available: false,
            level: "--".into(),
            health_percent: "--".into(),
            design_capacity_mah: 0,
            health_capacity_mah: 0,
            design_energy_wh: 0.0,
            health_energy_wh: 0.0,
            cycle_count: "--".into(),
            charging: false,
            charging_status_text: "未检测到电池".into(),
            charging_power: String::new(),
            power: "--".into(),
            voltage: "--".into(),
            current: "--".into(),
            temperature: "--".into(),
            estimated_endurance: "--".into(),
            nominal_voltage: 3.87,
            data_source: "none".into(),
        }
    }
}

pub struct BatteryProvider {
    available: bool,
    design_capacity_mah: u32,
    health_capacity_mah: u32,
    nominal_voltage: f64,
    design_energy_wh: f64,
    health_energy_wh: f64,
    health_percent: String,
    cycle_count: String,
    power_samples: VecDeque<f64>,
    // Cached sysfs paths (probed once at startup -> zero repeated open failures)
    voltage_path: Option<PathBuf>,
    current_path: Option<PathBuf>,
    temp_path: Option<PathBuf>,
    capacity_path: Option<PathBuf>,
    status_path: Option<PathBuf>,
}

impl BatteryProvider {
    pub fn new() -> Self {
        let mut bp = Self {
            available: false,
            design_capacity_mah: 0,
            health_capacity_mah: 0,
            nominal_voltage: 3.87,
            design_energy_wh: 0.0,
            health_energy_wh: 0.0,
            health_percent: "--".into(),
            cycle_count: "--".into(),
            power_samples: VecDeque::with_capacity(20),
            voltage_path: None,
            current_path: None,
            temp_path: None,
            capacity_path: None,
            status_path: None,
        };
        bp.probe_once();
        bp
    }

    pub fn design_capacity_mah(&self) -> u32 {
        self.design_capacity_mah
    }

    fn first_existing(paths: &[&str]) -> Option<PathBuf> {
        paths
            .iter()
            .map(PathBuf::from)
            .find(|p| p.is_file())
    }

    fn read_i64(path: &PathBuf) -> Option<i64> {
        fs::read_to_string(path).ok()?.trim().parse::<i64>().ok()
    }

    fn probe_once(&mut self) {
        self.capacity_path = Self::first_existing(&[
            "/sys/class/power_supply/battery/capacity",
            "/sys/class/power_supply/bms/capacity",
        ]);
        self.status_path = Self::first_existing(&[
            "/sys/class/power_supply/battery/status",
            "/sys/class/power_supply/bms/status",
        ]);
        self.voltage_path = Self::first_existing(&[
            "/sys/class/power_supply/battery/voltage_now",
            "/sys/class/power_supply/bms/voltage_now",
            "/sys/class/power_supply/battery/batt_vol",
        ]);
        self.current_path = Self::first_existing(&[
            "/sys/class/power_supply/battery/current_now",
            "/sys/class/power_supply/bms/current_now",
            "/sys/class/power_supply/battery/batt_current",
        ]);
        self.temp_path = Self::first_existing(&[
            "/sys/class/power_supply/battery/temp",
            "/sys/class/power_supply/bms/temp",
            "/sys/class/power_supply/battery/batt_temp",
        ]);

        self.available = self.capacity_path.is_some() || self.voltage_path.is_some();

        // Nominal voltage
        if let Some(p) = Self::first_existing(&[
            "/sys/class/power_supply/battery/voltage_nominal",
            "/sys/class/power_supply/bms/voltage_nominal",
            "/sys/class/power_supply/battery/voltage_min_design",
        ]) {
            if let Some(v) = Self::read_i64(&p).filter(|&v| v > 0) {
                if v >= 1_000_000 {
                    self.nominal_voltage = v as f64 / 1_000_000.0;
                } else if v >= 1_000 {
                    self.nominal_voltage = v as f64 / 1_000.0;
                }
            }
        }

        // Design capacity
        let mut design_mah = 0u32;
        for p in [
            "/sys/class/power_supply/battery/charge_full_design",
            "/sys/class/power_supply/bms/charge_full_design",
            "/sys/class/power_supply/BATT/charge_full_design",
            "/sys/class/power_supply/battery/energy_full_design",
            "/sys/class/power_supply/battery/batt_full_capacity",
        ] {
            if let Ok(raw) = fs::read_to_string(p) {
                if let Ok(val) = raw.trim().parse::<i64>() {
                    if val > 0 {
                        let mah = if p.contains("energy_") {
                            ((val as f64 / 1000.0) / self.nominal_voltage) as u32
                        } else if val >= 1_000_000 {
                            (val / 1000) as u32
                        } else if val >= 1_000 {
                            val as u32
                        } else {
                            0
                        };
                        if mah > 0 {
                            design_mah = mah;
                            break;
                        }
                    }
                }
            }
        }

        // Actual full-charge capacity
        let mut health_mah = 0u32;
        for p in [
            "/sys/class/power_supply/battery/charge_full",
            "/sys/class/power_supply/bms/charge_full",
            "/sys/class/power_supply/battery/fg_fullcapnom",
            "/sys/class/power_supply/bms/fg_fullcapnom",
            "/sys/class/power_supply/battery/energy_full",
            "/sys/class/power_supply/battery/full_cap",
        ] {
            if let Ok(raw) = fs::read_to_string(p) {
                if let Ok(val) = raw.trim().parse::<i64>() {
                    if val > 0 {
                        let mah = if p.contains("energy_") {
                            ((val as f64 / 1000.0) / self.nominal_voltage) as u32
                        } else if val >= 1_000_000 {
                            (val / 1000) as u32
                        } else if val >= 1_000 {
                            val as u32
                        } else {
                            0
                        };
                        if mah > 0 {
                            health_mah = mah;
                            break;
                        }
                    }
                }
            }
        }

        if design_mah == 0 && health_mah > 0 {
            design_mah = health_mah;
        }
        if health_mah == 0 && design_mah > 0 {
            health_mah = design_mah;
        }

        self.design_capacity_mah = design_mah;
        self.health_capacity_mah = health_mah;
        self.design_energy_wh = (f64::from(design_mah) * self.nominal_voltage) / 1000.0;
        self.health_energy_wh = (f64::from(health_mah) * self.nominal_voltage) / 1000.0;

        if design_mah > 0 && health_mah > 0 {
            let ratio = ((f64::from(health_mah) / f64::from(design_mah)) * 100.0).min(100.0);
            self.health_percent = format!("{ratio:.1}%");
        } else {
            self.health_percent = "--".into();
        }

        // Cycle count
        for p in [
            "/sys/class/power_supply/battery/cycle_count",
            "/sys/class/power_supply/bms/cycle_count",
            "/sys/class/power_supply/battery/battery_cycle",
            "/sys/class/power_supply/bms/battery_cycle",
        ] {
            if let Ok(raw) = fs::read_to_string(p) {
                if let Ok(c) = raw.trim().parse::<u32>() {
                    if c < 5000 {
                        self.cycle_count = format!("{c} 次");
                        break;
                    }
                }
            }
        }
    }

    pub fn collect(&mut self) -> BatteryHealthInfo {
        if !self.available {
            return BatteryHealthInfo::default();
        }

        let level_opt = self
            .capacity_path
            .as_ref()
            .and_then(Self::read_i64)
            .map(|v| v.clamp(0, 100) as u32);

        let status_str = self
            .status_path
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Discharging".to_string());

        let v_mv = self
            .voltage_path
            .as_ref()
            .and_then(Self::read_i64)
            .and_then(|v| {
                if v >= 1_000_000 {
                    Some((v / 1000) as i32)
                } else if v >= 1_000 {
                    Some(v as i32)
                } else {
                    None
                }
            });

        let i_ma = self
            .current_path
            .as_ref()
            .and_then(Self::read_i64)
            .and_then(|v| {
                if v == 0 {
                    None
                } else if v.abs() >= 10_000 {
                    Some((v / 1000) as i32)
                } else {
                    Some(v as i32)
                }
            });

        let bat_temp = self
            .temp_path
            .as_ref()
            .and_then(Self::read_i64)
            .filter(|&raw| raw > 0)
            .map(|raw| {
                if raw > 1000 {
                    (raw / 1000).to_string()
                } else if raw > 100 {
                    (raw / 10).to_string()
                } else {
                    raw.to_string()
                }
            })
            .unwrap_or_else(|| "--".to_string());

        self.compute_snapshot(v_mv, i_ma, level_opt, &status_str, bat_temp)
    }

    pub fn compute_snapshot(
        &mut self,
        v_mv: Option<i32>,
        i_ma: Option<i32>,
        level_opt: Option<u32>,
        status_str: &str,
        bat_temp: String,
    ) -> BatteryHealthInfo {
        let is_charging = matches!(status_str, "Charging" | "Full");
        let charging_status_text = match status_str {
            "Charging" => "充电中",
            "Full" => "已充满",
            _ => "电池供电",
        }
        .to_string();

        let mut raw_power_w: Option<f64> = None;
        let v_str = v_mv
            .map(|v| format!("{:.2} V", f64::from(v) / 1000.0))
            .unwrap_or_else(|| "--".into());
        let i_str = i_ma
            .map(|i| {
                if i < 0 {
                    format!("{i} mA")
                } else {
                    format!("+{i} mA")
                }
            })
            .unwrap_or_else(|| "--".into());

        let p_str = if let (Some(v), Some(i)) = (v_mv, i_ma) {
            let w = (f64::from(v) * f64::from(i.abs())) / 1_000_000.0;
            raw_power_w = Some(w);
            format!("{w:.2} W")
        } else {
            "--".into()
        };

        let charging_power = match (is_charging, raw_power_w) {
            (true, Some(w)) if w > 0.0 => format!("{w:.1} W"),
            _ => String::new(),
        };

        if !is_charging {
            if let Some(w) = raw_power_w {
                if w > 0.05 && w < 25.0 {
                    if self.power_samples.len() >= 20 {
                        self.power_samples.pop_front();
                    }
                    self.power_samples.push_back(w);
                }
            }
        }

        let estimated_endurance = if is_charging {
            if !charging_power.is_empty() {
                format!("⚡ {charging_status_text} ({charging_power})")
            } else {
                format!("⚡ {charging_status_text}")
            }
        } else if let Some(lvl) = level_opt {
            let base_wh = if self.health_energy_wh > 0.0 {
                self.health_energy_wh
            } else {
                self.design_energy_wh
            };
            if base_wh > 0.0 {
                let avg_w = if !self.power_samples.is_empty() {
                    let sum: f64 = self.power_samples.iter().sum();
                    (sum / self.power_samples.len() as f64).max(0.25)
                } else {
                    raw_power_w.filter(|&w| w > 0.08 && w < 15.0).unwrap_or(0.65)
                };
                let remain_wh = base_wh * (f64::from(lvl) / 100.0);
                let hours = (remain_wh / avg_w).min(99.0);
                let hrs = hours as u32;
                let mins = ((hours - f64::from(hrs)) * 60.0).max(0.0) as u32;
                format!("≈ {hrs}小时 {mins}分")
            } else {
                "--".into()
            }
        } else {
            "--".into()
        };

        BatteryHealthInfo {
            available: true,
            level: level_opt.map(|l| l.to_string()).unwrap_or_else(|| "--".into()),
            health_percent: self.health_percent.clone(),
            design_capacity_mah: self.design_capacity_mah,
            health_capacity_mah: self.health_capacity_mah,
            design_energy_wh: self.design_energy_wh,
            health_energy_wh: self.health_energy_wh,
            cycle_count: self.cycle_count.clone(),
            charging: is_charging,
            charging_status_text,
            charging_power,
            power: p_str,
            voltage: v_str,
            current: i_str,
            temperature: bat_temp,
            estimated_endurance,
            nominal_voltage: self.nominal_voltage,
            data_source: "sysfs_battery".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endurance_and_charging_state_are_accurate() {
        let mut bp = BatteryProvider {
            available: true,
            design_capacity_mah: 5000,
            health_capacity_mah: 4700,
            nominal_voltage: 3.87,
            design_energy_wh: 19.35,
            health_energy_wh: 18.189,
            health_percent: "94.0%".into(),
            cycle_count: "120 次".into(),
            power_samples: VecDeque::new(),
            voltage_path: None,
            current_path: None,
            temp_path: None,
            capacity_path: None,
            status_path: None,
        };

        let discharging = bp.compute_snapshot(Some(4000), Some(-250), Some(50), "Discharging", "30".into());
        assert!(!discharging.charging);
        assert_eq!(discharging.power, "1.00 W");
        assert!(discharging.estimated_endurance.starts_with("≈ 9小时"));

        let charging = bp.compute_snapshot(Some(4200), Some(2000), Some(80), "Charging", "34".into());
        assert!(charging.charging);
        assert_eq!(charging.charging_power, "8.4 W");
        assert!(charging.estimated_endurance.contains("充电中"));
    }
}
