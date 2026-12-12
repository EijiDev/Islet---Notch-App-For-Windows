// Click-through for the island: everything inside the current visual
// bounds (pushed from the frontend as it morphs between pill and panel)
// is HTCLIENT, everything outside is HTTRANSPARENT so clicks fall through
// to whatever's beneath the window on the desktop.
//
// Known Phase 1 simplification: this tests against a bounding rectangle,
// not per-pixel alpha, so the rounded corners of the pill/panel are very
// slightly clickable past their visual radius. Fine for now; a per-pixel
// test would mean reading back the webview's rendered alpha on every
// WM_NCHITTEST, which is far too expensive for a message that fires on
// every mouse move.

use serde::Deserialize;
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    HTCLIENT, HTTRANSPARENT, WM_NCDESTROY, WM_NCHITTEST,
};

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct HitBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub type SharedBounds = Arc<Mutex<HitBounds>>;

/// Installs the WM_NCHITTEST subclass on `hwnd` and returns the shared
/// bounds handle so Tauri commands can update it later.
pub fn install(hwnd: HWND) -> SharedBounds {
    let bounds: SharedBounds = Arc::new(Mutex::new(HitBounds::default()));
    // Leaked into the subclass's ref-data slot; reclaimed and dropped on
    // WM_NCDESTROY in `subclass_proc` below.
    let ref_data = Box::into_raw(Box::new(bounds.clone())) as usize;

    unsafe {
        SetWindowSubclass(hwnd, Some(subclass_proc), 1, ref_data)
            .expect("SetWindowSubclass should succeed on a freshly created window");
    }

    bounds
}

pub fn update(bounds: &SharedBounds, new_bounds: HitBounds) {
    *bounds.lock().unwrap() = new_bounds;
}

unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uidsubclass: usize,
    dwrefdata: usize,
) -> LRESULT {
    let bounds_ptr = dwrefdata as *const SharedBounds;

    if msg == WM_NCHITTEST {
        let mut pt = POINT {
            x: (lparam.0 & 0xFFFF) as i16 as i32,
            y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
        };
        let _ = ScreenToClient(hwnd, &mut pt);

        let dpi = GetDpiForWindow(hwnd).max(96) as f64;
        let scale = dpi / 96.0;
        let logical_x = pt.x as f64 / scale;
        let logical_y = pt.y as f64 / scale;

        let bounds = (*bounds_ptr).lock().unwrap();
        // The visible shape sits inside shadow margins, so test the actual
        // rect, not one anchored at the window origin.
        let inside = logical_x >= bounds.x
            && logical_y >= bounds.y
            && logical_x <= bounds.x + bounds.width
            && logical_y <= bounds.y + bounds.height;
        drop(bounds);

        return LRESULT(if inside { HTCLIENT as isize } else { HTTRANSPARENT as isize });
    }

    if msg == WM_NCDESTROY {
        drop(Box::from_raw(bounds_ptr as *mut SharedBounds));
    }

    DefSubclassProc(hwnd, msg, wparam, lparam)
}
