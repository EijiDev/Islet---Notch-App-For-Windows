// Applies the DWM system backdrop (Mica/Acrylic) for the `glass` finish.
// Gated on Windows build number because DWMWA_SYSTEMBACKDROP_TYPE only
// exists from 22H2 (build 22621) onward; older Win11 (21H2, build 22000)
// needs the undocumented DWMWA_MICA_EFFECT (1029); anything older than
// that has no backdrop API at all and must fall back to a flat color.
//
// The caller (lib.rs) is responsible for also setting the WebView2
// background to transparent when this returns true for `glass` — without
// that, the backdrop is rendered but the opaque webview surface hides it
// completely, which is the single easiest way for this feature to look
// "broken" while actually working correctly at the Win32 layer.

use windows::Win32::Foundation::{BOOL, HWND};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};

const DWMWA_MICA_EFFECT: u32 = 1029; // undocumented, pre-22H2 Mica attribute

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackdropSupport {
    SystemBackdropType, // 22H2+
    LegacyMica,          // 21H2
    None,                // Windows 10 or earlier
}

pub fn detect_support() -> BackdropSupport {
    match current_build_number() {
        Some(build) if build >= 22621 => BackdropSupport::SystemBackdropType,
        Some(build) if build >= 22000 => BackdropSupport::LegacyMica,
        _ => BackdropSupport::None,
    }
}

fn current_build_number() -> Option<u32> {
    unsafe {
        let subkey = windows::core::w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion");
        let value = windows::core::w!("CurrentBuildNumber");
        let mut buf = [0u16; 32];
        let mut size = (buf.len() * 2) as u32;

        let status = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            subkey,
            value,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        );

        if status.is_err() {
            return None;
        }

        let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
        String::from_utf16(&buf[..len]).ok()?.trim().parse().ok()
    }
}

/// Returns true if a real DWM backdrop was applied; false means the caller
/// should force the `solid` finish instead (and should NOT make the
/// webview background transparent, or content will render on black).
pub fn apply_glass(hwnd: HWND) -> bool {
    match detect_support() {
        BackdropSupport::SystemBackdropType => unsafe {
            let backdrop_type = DWMSBT_MAINWINDOW;
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop_type as *const _ as *const _,
                std::mem::size_of_val(&backdrop_type) as u32,
            )
            .is_ok()
        },
        BackdropSupport::LegacyMica => unsafe {
            let enabled = BOOL(1);
            DwmSetWindowAttribute(
                hwnd,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(DWMWA_MICA_EFFECT as i32),
                &enabled as *const _ as *const _,
                std::mem::size_of_val(&enabled) as u32,
            )
            .is_ok()
        },
        BackdropSupport::None => false,
    }
}
