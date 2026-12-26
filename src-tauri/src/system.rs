use serde::Serialize;
use std::sync::Mutex;
use sysinfo::System;

pub struct SysMonitorState {
    pub sys: Mutex<System>,
}

impl SysMonitorState {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self {
            sys: Mutex::new(sys),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    pub cpu_percent: f32,
    pub ram_percent: f32,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub battery_percent: Option<u8>,
    pub is_charging: bool,
    pub on_ac_power: bool,
    pub volume_percent: u8,
    pub is_muted: bool,
    pub platform: String,
}

pub fn collect_stats(state: &SysMonitorState) -> SystemStats {
    let (cpu_percent, ram_percent, ram_used_gb, ram_total_gb) = {
        let mut sys = state.sys.lock().unwrap();
        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let cpu = sys.global_cpu_usage();
        let total = sys.total_memory() as f64;
        let used = sys.used_memory() as f64;
        let ram_pct = if total > 0.0 {
            ((used / total) * 100.0) as f32
        } else {
            0.0
        };
        let gb = 1024.0 * 1024.0 * 1024.0;
        (cpu, ram_pct, used / gb, total / gb)
    };

    let (battery_percent, is_charging, on_ac_power) = read_battery();
    let (volume_percent, is_muted) = read_volume();

    SystemStats {
        cpu_percent,
        ram_percent,
        ram_used_gb,
        ram_total_gb,
        battery_percent,
        is_charging,
        on_ac_power,
        volume_percent,
        is_muted,
        platform: std::env::consts::OS.to_string(),
    }
}

#[cfg(target_os = "macos")]
fn read_battery() -> (Option<u8>, bool, bool) {
    use std::process::Command;

    if let Ok(out) = Command::new("pmset").args(["-g", "batt"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        let on_ac = text.contains("AC Power");
        let is_charging = text.contains("; charging;");
        for token in text.split_whitespace() {
            if let Some(num_str) = token.strip_suffix("%;") {
                if let Ok(pct) = num_str.parse::<u8>() {
                    return (Some(pct), is_charging, on_ac);
                }
            }
        }
    }
    (None, false, true)
}

#[cfg(target_os = "macos")]
fn read_volume() -> (u8, bool) {
    use std::process::Command;

    let script = "set v to get volume settings\nreturn (output volume of v as string) & \",\" & (output muted of v as string)";
    if let Ok(out) = Command::new("osascript").arg("-e").arg(script).output() {
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let parts: Vec<&str> = text.split(',').collect();
        if parts.len() == 2 {
            let vol = parts[0].trim().parse::<u8>().unwrap_or(50);
            let muted = parts[1].trim() == "true";
            return (vol, muted);
        }
    }
    (50, false)
}

#[cfg(target_os = "macos")]
pub fn set_volume(percent: u8) -> Result<(), String> {
    use std::process::Command;

    let clamped = percent.min(100);
    let script = format!("set volume output volume {}", clamped);
    Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn read_battery() -> (Option<u8>, bool, bool) {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let ps = "Get-CimInstance -ClassName Win32_Battery | Select-Object -First 1 | ForEach-Object { \"$($_.EstimatedChargeRemaining),$($_.BatteryStatus)\" }";
    if let Ok(out) = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let parts: Vec<&str> = text.split(',').collect();
        if parts.len() == 2 {
            if let Ok(pct) = parts[0].trim().parse::<u8>() {
                let status = parts[1].trim().parse::<u8>().unwrap_or(1);
                let on_ac = status == 2 || status == 6 || status == 7 || status == 8 || status == 9;
                let charging = status == 6 || status == 7 || status == 8 || status == 9;
                return (Some(pct), charging, on_ac);
            }
        }
    }
    (None, false, true)
}

#[cfg(target_os = "windows")]
fn read_volume() -> (u8, bool) {
    // Lightweight default for Windows without spawning heavy COM scripts every second
    (70, false)
}

#[cfg(target_os = "windows")]
pub fn set_volume(_percent: u8) -> Result<(), String> {
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn read_battery() -> (Option<u8>, bool, bool) {
    (None, false, true)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn read_volume() -> (u8, bool) {
    (50, false)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn set_volume(_percent: u8) -> Result<(), String> {
    Ok(())
}
