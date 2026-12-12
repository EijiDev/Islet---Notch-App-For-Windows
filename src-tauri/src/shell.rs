// Small shell integrations used by several widgets: opening URLs/files,
// dragging shelf files out to other apps, sampling a screen pixel, and
// the full-screen ruler overlay window.

use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC, CLR_INVALID};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SW_SHOWNORMAL};

fn shell_open(target: &str) -> Result<(), String> {
    // ShellExecute returns a pseudo-HINSTANCE; values <= 32 are errors.
    let result = unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL)
    };
    if result.0 as isize <= 32 {
        return Err(format!("could not open {target}"));
    }
    Ok(())
}

/// Opens an http(s) URL in the default browser. Other schemes are refused
/// so a crafted link in a note/clipboard entry can't launch arbitrary
/// protocol handlers (ms-msdt:, file:, ...).
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    let lower = url.trim().to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("only http(s) URLs can be opened".into());
    }
    shell_open(url.trim())
}

/// Opens a file the user put on the Files shelf with its default app.
#[tauri::command]
pub fn open_path(path: String) -> Result<(), String> {
    if !std::path::Path::new(&path).exists() {
        return Err("file no longer exists".into());
    }
    shell_open(&path)
}

#[tauri::command]
pub fn reveal_path(path: String) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{path}\""))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Starts a native OLE drag (CF_HDROP) so shelf files can be dropped into
/// any app. Must run on the UI thread; DoDragDrop runs its own modal loop
/// until the drop completes.
#[tauri::command]
pub fn start_file_drag(window: tauri::WebviewWindow, paths: Vec<String>) -> Result<(), String> {
    let paths: Vec<std::path::PathBuf> = paths
        .into_iter()
        .map(std::path::PathBuf::from)
        .filter(|p| p.exists())
        .collect();
    if paths.is_empty() {
        return Err("no files to drag".into());
    }
    let w = window.clone();
    window
        .run_on_main_thread(move || {
            let preview = drag::Image::Raw(include_bytes!("../icons/32x32.png").to_vec());
            let _ = drag::start_drag(
                &w,
                drag::DragItem::Files(paths),
                preview,
                |_result, _pos| {},
                drag::Options::default(),
            );
        })
        .map_err(|e| e.to_string())
}

/// Color of the screen pixel under the cursor, as #rrggbb. Fallback for
/// when the WebView's EyeDropper API isn't available.
#[tauri::command]
pub fn pick_screen_color() -> Result<String, String> {
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt).map_err(|e| e.to_string())?;
        let hdc = GetDC(None);
        let color = GetPixel(hdc, pt.x, pt.y);
        ReleaseDC(None, hdc);
        if color.0 == CLR_INVALID {
            return Err("could not read pixel".into());
        }
        let c = color.0;
        Ok(format!("#{:02x}{:02x}{:02x}", c & 0xff, (c >> 8) & 0xff, (c >> 16) & 0xff))
    }
}

/// Opens a transparent full-screen overlay on the monitor under the cursor
/// for measuring with the screen ruler. Async on purpose (like
/// open_onboarding): creating a webview from a sync command invoked by
/// another webview can stall WebView2, leaving the overlay blank.
#[tauri::command]
pub async fn open_ruler(app: AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("ruler") {
        let _ = existing.set_focus();
        return Ok(());
    }

    let cursor = app.cursor_position().map_err(|e| e.to_string())?;
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    let monitor = monitors
        .iter()
        .find(|m| {
            let p = m.position();
            let s = m.size();
            cursor.x >= p.x as f64
                && cursor.y >= p.y as f64
                && cursor.x < (p.x + s.width as i32) as f64
                && cursor.y < (p.y + s.height as i32) as f64
        })
        .or(monitors.first())
        .ok_or("no monitor found")?;

    let window = WebviewWindowBuilder::new(&app, "ruler", WebviewUrl::App("ruler.html".into()))
        .additional_browser_args(crate::WEBVIEW_ARGS)
        .title("Screen ruler")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;

    let p = monitor.position();
    let s = monitor.size();
    window
        .set_position(PhysicalPosition::new(p.x, p.y))
        .and_then(|_| window.set_size(PhysicalSize::new(s.width, s.height)))
        .and_then(|_| window.show())
        .and_then(|_| window.set_focus())
        .map_err(|e| e.to_string())
}

/// Opens (or focuses) the settings window. Async: it creates a webview
/// (see open_ruler).
#[tauri::command]
pub async fn open_settings(app: AppHandle) -> Result<(), String> {
    crate::settings_window(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn close_ruler(app: AppHandle) {
    if let Some(window) = app.get_webview_window("ruler") {
        let _ = window.close();
    }
}
