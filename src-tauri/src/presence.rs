// Keeps the island where it belongs and out of the way:
// * hides it while a fullscreen app / game / presentation is in the
//   foreground on the island's monitor, and brings it back afterwards
//   (without stealing focus);
// * re-places it if the monitor layout or DPI changed underneath it.
//
// A 1 s poll instead of WinEvent hooks: a fullscreen switch can happen
// without a foreground change (a video going fullscreen inside the same
// browser window), and the checks are a handful of cheap user32 calls.

use crate::island_window;
use crate::settings::SettingsState;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetDesktopWindow, GetForegroundWindow, GetShellWindow, GetWindowRect,
    GetWindowThreadProcessId, IsZoomed, ShowWindow, SW_HIDE, SW_SHOWNOACTIVATE,
};

pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::Builder::new()
        .name("island-presence".into())
        .spawn(move || {
            let mut hidden = false;
            loop {
                std::thread::sleep(Duration::from_millis(1000));
                let Some(island) = app.get_webview_window("island") else { continue };
                let Ok(raw) = island.hwnd() else { continue };
                let hwnd = HWND(raw.0);
                let done = app.state::<SettingsState>().0.lock().unwrap().onboarding_done;
                if !done {
                    continue;
                }

                let fs = unsafe { fullscreen_on(hwnd) };
                if fs != hidden {
                    hidden = fs;
                    let _ = app.emit_to("island", "island:fullscreen", fs);
                    unsafe {
                        let _ = ShowWindow(hwnd, if fs { SW_HIDE } else { SW_SHOWNOACTIVATE });
                    }
                }
                if !hidden && island_window::misplaced(hwnd) {
                    island_window::place(hwnd);
                }
            }
        })
        .expect("spawn island presence thread");
}

unsafe fn fullscreen_on(island: HWND) -> bool {
    // Exclusive D3D games and presentation mode don't always own a
    // monitor-sized foreground window, so ask the shell first.
    if let Ok(q) = SHQueryUserNotificationState() {
        if q == QUNS_RUNNING_D3D_FULL_SCREEN || q == QUNS_PRESENTATION_MODE {
            return true;
        }
    }

    let fg = GetForegroundWindow();
    if fg.0.is_null() || fg == GetShellWindow() || fg == GetDesktopWindow() {
        return false;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(fg, Some(&mut pid));
    if pid == std::process::id() {
        return false;
    }
    let mut buf = [0u16; 64];
    let n = GetClassNameW(fg, &mut buf).max(0) as usize;
    let class = String::from_utf16_lossy(&buf[..n]);
    if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
        return false;
    }
    // A maximized window isn't fullscreen (its rect overhangs the monitor
    // by the resize border, which would otherwise look like "covers it").
    if IsZoomed(fg).as_bool() {
        return false;
    }

    let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
    if mon != MonitorFromWindow(island, MONITOR_DEFAULTTONEAREST) {
        return false;
    }
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !GetMonitorInfoW(mon, &mut info).as_bool() {
        return false;
    }
    let mut r = RECT::default();
    if GetWindowRect(fg, &mut r).is_err() {
        return false;
    }
    let m = info.rcMonitor;
    r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
}
