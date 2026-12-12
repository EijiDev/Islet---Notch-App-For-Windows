use crate::hittest::{self, HitBounds, SharedBounds};
use std::sync::Mutex;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER,
};

/// Initial logical size; the frontend sizes the window to the notch right
/// after it loads.
const INITIAL_WIDTH: f64 = 200.0;
const INITIAL_HEIGHT: f64 = 48.0;

pub struct IslandState {
    pub hit_bounds: SharedBounds,
}

/// Last logical size the frontend asked for, so placement can be re-derived
/// when the monitor layout or DPI changes (see `presence.rs`).
static LAST_SIZE: Mutex<(f64, f64)> = Mutex::new((INITIAL_WIDTH, INITIAL_HEIGHT));

pub fn create(app: &tauri::AppHandle, visible: bool) -> tauri::Result<tauri::WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, "island", WebviewUrl::App("island.html".into()))
        .additional_browser_args(crate::WEBVIEW_ARGS)
        .title("Island")
        .inner_size(INITIAL_WIDTH, INITIAL_HEIGHT)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible(visible)
        .build()?;

    let hwnd = HWND(window.hwnd()?.0);
    let hit_bounds = hittest::install(hwnd);
    place(hwnd);

    app.manage(IslandState { hit_bounds });
    Ok(window)
}

/// Target rect (physical px): horizontally centered on the window's
/// monitor, top edge flush with the monitor's top edge (it's a notch).
fn target_rect(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let scale = dx.max(96) as f64 / 96.0;

        let (lw, lh) = *LAST_SIZE.lock().unwrap();
        let w = (lw * scale).round() as i32;
        let h = (lh * scale).round() as i32;
        let m = info.rcMonitor;
        let x = m.left + ((m.right - m.left) - w) / 2;
        Some(RECT { left: x, top: m.top, right: x + w, bottom: m.top + h })
    }
}

/// Size + position in one SetWindowPos, so a resize never shows a frame
/// where the window has grown but not yet re-centered.
pub fn place(hwnd: HWND) {
    if let Some(r) = target_rect(hwnd) {
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

/// True if the window is not where `place` would put it (monitor layout
/// or DPI changed underneath it).
pub fn misplaced(hwnd: HWND) -> bool {
    let Some(t) = target_rect(hwnd) else { return false };
    let mut r = RECT::default();
    unsafe {
        if GetWindowRect(hwnd, &mut r).is_err() {
            return false;
        }
    }
    (r.left - t.left).abs() > 1
        || (r.top - t.top).abs() > 1
        || ((r.right - r.left) - (t.right - t.left)).abs() > 1
        || ((r.bottom - r.top) - (t.bottom - t.top)).abs() > 1
}

#[tauri::command]
pub fn resize_island(window: tauri::WebviewWindow, width: f64, height: f64) -> Result<(), String> {
    *LAST_SIZE.lock().unwrap() = (width, height);
    let hwnd = HWND(window.hwnd().map_err(|e| e.to_string())?.0);
    place(hwnd);
    Ok(())
}

/// WebView2 memory target level. `low` while the island is collapsed:
/// WebView2 then trims renderer and GPU caches it can rebuild (the
/// collapsed notch barely paints); back to normal before the panel opens
/// so the morph isn't paying for cache misses.
#[tauri::command]
pub fn island_memory(window: tauri::WebviewWindow, low: bool) -> Result<(), String> {
    window
        .with_webview(move |wv| unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::{
                ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
            };
            use wv2_core::Interface;
            let Ok(core) = wv.controller().CoreWebView2() else { return };
            // ICoreWebView2_19 needs WebView2 runtime 114+; older ones just
            // keep the default level.
            if let Ok(v19) = core.cast::<ICoreWebView2_19>() {
                let level = if low {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                };
                let _ = v19.SetMemoryUsageTargetLevel(level);
            }
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_hit_bounds(
    state: tauri::State<IslandState>,
    bounds: HitBounds,
) -> Result<(), String> {
    hittest::update(&state.hit_bounds, bounds);
    Ok(())
}

/// Applies the DWM backdrop for a rectangular window. Not used by the
/// island (Mica fills the whole window rect and would show around the
/// notch silhouette); kept for the Phase 4 taskbar.
#[allow(dead_code)]
pub fn apply_glass_backdrop(window: &tauri::WebviewWindow) -> bool {
    match window.hwnd() {
        Ok(raw) => crate::backdrop::apply_glass(HWND(raw.0)),
        Err(_) => false,
    }
}
