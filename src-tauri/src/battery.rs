use serde::Serialize;
use windows::Win32::System::Power::GetSystemPowerStatus;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct BatteryStatus {
    pub percent: f64,
    pub charging: bool,
}

#[tauri::command]
pub fn get_battery_status() -> Result<BatteryStatus, String> {
    unsafe {
        let mut status = std::mem::zeroed();
        GetSystemPowerStatus(&mut status).map_err(|e| e.to_string())?;

        // BatteryLifePercent is 0-100, or 255 if unknown (e.g. no battery
        // present / desktop PC) — surface that as an error so the frontend
        // can simply hide the battery chip instead of showing "255%".
        if status.BatteryLifePercent == 255 {
            return Err("no battery present".into());
        }

        Ok(BatteryStatus {
            percent: status.BatteryLifePercent as f64,
            charging: status.ACLineStatus == 1,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryDetails {
    present: bool,
    percent: Option<f64>,
    ac_online: bool,
    charging: bool,
    /// Full-charge capacity as % of design capacity (wear level).
    health_percent: Option<f64>,
    design_mwh: Option<i32>,
    full_mwh: Option<i32>,
    remaining_mwh: Option<i32>,
    /// Positive while charging, negative while discharging.
    rate_mw: Option<i32>,
    seconds_remaining: Option<u32>,
    seconds_to_full: Option<u32>,
}

// Capacity/rate numbers come from the WinRT AggregateBattery report, which
// combines all installed batteries the same way the Settings app does.
// GetSystemPowerStatus is kept for AC state and the OS's own runtime
// estimate, which is smoothed better than anything we'd compute from a
// single instantaneous rate sample.
#[tauri::command]
pub fn get_battery_details() -> Result<BatteryDetails, String> {
    use windows::Devices::Power::Battery;
    use windows::System::Power::BatteryStatus as WinBatteryStatus;

    let mut power = unsafe { std::mem::zeroed() };
    unsafe { GetSystemPowerStatus(&mut power) }.map_err(|e| e.to_string())?;
    let ac_online = power.ACLineStatus == 1;

    let report = Battery::AggregateBattery()
        .and_then(|b| b.GetReport())
        .map_err(|e| e.to_string())?;
    let status = report.Status().map_err(|e| e.to_string())?;
    if status == WinBatteryStatus::NotPresent {
        return Ok(BatteryDetails {
            present: false,
            percent: None,
            ac_online,
            charging: false,
            health_percent: None,
            design_mwh: None,
            full_mwh: None,
            remaining_mwh: None,
            rate_mw: None,
            seconds_remaining: None,
            seconds_to_full: None,
        });
    }

    let design = report.DesignCapacityInMilliwattHours().and_then(|r| r.Value()).ok();
    let full = report.FullChargeCapacityInMilliwattHours().and_then(|r| r.Value()).ok();
    let remaining = report.RemainingCapacityInMilliwattHours().and_then(|r| r.Value()).ok();
    let rate = report.ChargeRateInMilliwatts().and_then(|r| r.Value()).ok();

    let health_percent = match (design, full) {
        (Some(d), Some(f)) if d > 0 => Some((f as f64 / d as f64 * 100.0).min(100.0)),
        _ => None,
    };
    let percent = match (full, remaining) {
        (Some(f), Some(r)) if f > 0 => Some((r as f64 / f as f64 * 100.0).clamp(0.0, 100.0)),
        _ if power.BatteryLifePercent != 255 => Some(power.BatteryLifePercent as f64),
        _ => None,
    };
    let charging = status == WinBatteryStatus::Charging;
    let seconds_to_full = match (charging, full, remaining, rate) {
        (true, Some(f), Some(r), Some(rate)) if rate > 0 && f > r => {
            Some(((f - r) as f64 / rate as f64 * 3600.0) as u32)
        }
        _ => None,
    };

    Ok(BatteryDetails {
        present: true,
        percent,
        ac_online,
        charging,
        health_percent,
        design_mwh: design,
        full_mwh: full,
        remaining_mwh: remaining,
        rate_mw: rate,
        // u32::MAX means "unknown" (or on AC).
        seconds_remaining: (power.BatteryLifeTime != u32::MAX && !ac_online)
            .then_some(power.BatteryLifeTime),
        seconds_to_full,
    })
}
