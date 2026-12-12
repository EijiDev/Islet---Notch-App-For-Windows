// Charger plug/unplug and display-brightness changes, via power-setting
// notifications delivered to a callback (DEVICE_NOTIFY_CALLBACK) — no
// window, no message loop, no polling.
//
// Each registration fires once immediately with the current value; that
// first delivery is swallowed so the island doesn't announce "Charging"
// on every app start.
//
// Brightness: GUID_VIDEO_CURRENT_MONITOR_BRIGHTNESS reports the internal
// panel's brightness when it changes (laptops). External monitors (DDC/CI)
// don't raise it, and Windows' own brightness OSD can't be suppressed —
// brightness keys are handled in firmware/driver, not as virtual keys.

use serde::Serialize;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter};
use windows::core::GUID;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Power::{
    GetSystemPowerStatus, PowerSettingRegisterNotification, DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS,
    HPOWERNOTIFY, POWERBROADCAST_SETTING, SYSTEM_POWER_STATUS,
};
use windows::Win32::UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_POWERSETTINGCHANGE};

const GUID_ACDC_POWER_SOURCE: GUID = GUID::from_u128(0x5d3e9a59_e9d5_4b00_a6bd_ff34ff516548);
const GUID_VIDEO_CURRENT_MONITOR_BRIGHTNESS: GUID =
    GUID::from_u128(0x8ffee2c6_2d01_46be_adb9_398addc5b4ff);

static APP: OnceLock<AppHandle> = OnceLock::new();
static SEEN_ACDC: AtomicBool = AtomicBool::new(false);
static SEEN_BRIGHTNESS: AtomicBool = AtomicBool::new(false);
static LAST_ACDC: AtomicU32 = AtomicU32::new(u32::MAX);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PowerChanged {
    ac_online: bool,
    percent: Option<u8>,
}

#[derive(Clone, Serialize)]
struct BrightnessChanged {
    level: u32,
}

unsafe extern "system" fn on_power(_context: *const c_void, kind: u32, setting: *const c_void) -> u32 {
    if kind != PBT_POWERSETTINGCHANGE || setting.is_null() {
        return 0;
    }
    let s = &*(setting as *const POWERBROADCAST_SETTING);
    if s.DataLength < 4 {
        return 0;
    }
    let value = std::ptr::read_unaligned(s.Data.as_ptr() as *const u32);
    let Some(app) = APP.get() else { return 0 };

    if s.PowerSetting == GUID_ACDC_POWER_SOURCE {
        let previous = LAST_ACDC.swap(value, Ordering::SeqCst);
        if !SEEN_ACDC.swap(true, Ordering::SeqCst) || previous == value {
            return 0;
        }
        let mut status = SYSTEM_POWER_STATUS::default();
        let _ = GetSystemPowerStatus(&mut status);
        // BatteryFlag 128 = no system battery: plugging/unplugging a
        // desktop's UPS isn't worth announcing.
        if status.BatteryFlag == 128 {
            return 0;
        }
        let _ = app.emit(
            "power:changed",
            PowerChanged {
                ac_online: value == 0, // 0 = AC, 1 = DC (battery), 2 = short-term (UPS)
                percent: (status.BatteryLifePercent != 255).then_some(status.BatteryLifePercent),
            },
        );
    } else if s.PowerSetting == GUID_VIDEO_CURRENT_MONITOR_BRIGHTNESS {
        if !SEEN_BRIGHTNESS.swap(true, Ordering::SeqCst) {
            return 0;
        }
        let _ = app.emit("osd:brightness", BrightnessChanged { level: value.min(100) });
    }
    0
}

pub fn start(app: &AppHandle) {
    let _ = APP.set(app.clone());
    for guid in [GUID_ACDC_POWER_SOURCE, GUID_VIDEO_CURRENT_MONITOR_BRIGHTNESS] {
        // The subscribe parameters must outlive the registration, which
        // lasts for the life of the process.
        let params: &'static mut DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS =
            Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
                Callback: Some(on_power),
                Context: std::ptr::null_mut(),
            }));
        let mut handle = HPOWERNOTIFY::default();
        let result = unsafe {
            PowerSettingRegisterNotification(
                &guid,
                DEVICE_NOTIFY_CALLBACK,
                HANDLE(params as *mut _ as *mut c_void),
                &mut handle as *mut HPOWERNOTIFY as *mut *mut c_void,
            )
        };
        if result.is_err() {
            eprintln!("[power] could not subscribe to {guid:?}: {result:?}");
        }
    }
}
