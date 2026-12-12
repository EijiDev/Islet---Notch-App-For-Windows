mod apps;
mod backdrop;
mod battery;
mod clipboard;
mod hittest;
mod island_window;
mod media;
mod notifications;
mod power_events;
mod presence;
mod settings;
mod shell;
mod store;
mod system_stats;
mod usage;
mod volume;
mod winrt_util;

use settings::SettingsState;
use std::sync::Mutex;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        // In-app updates from the GitHub release (see plugins.updater).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let initial_settings = settings::load(app.handle());
            let onboarding_done = initial_settings.onboarding_done;
            app.manage(SettingsState(Mutex::new(initial_settings)));
            app.manage(system_stats::SystemMonitor::new());
            usage::start(app.handle());
            clipboard::start(app.handle());
            // Phase 3 live-activity sources.
            media::start(app.handle());
            power_events::start(app.handle());
            volume::start(app.handle());
            notifications::start(app.handle());

            // First run: the onboarding window comes first and the island
            // only appears (animating in from the top edge) once it's done.
            island_window::create(app.handle(), onboarding_done)?;
            if !onboarding_done {
                onboarding_window(app.handle())?;
            }
            presence::start(app.handle());
            // No DWM system backdrop on the island: Mica/Acrylic always fills
            // the whole window *rectangle*, which would paint a gray box
            // around the "pour" silhouette (the notch neck and the panel's
            // rounded corners). The `glass` finish is drawn in CSS instead
            // (translucent tint, no backdrop-filter). backdrop.rs stays
            // for the future taskbar, which is a plain rectangle.

            // The settings window is created on demand (shell::open_settings)
            // and destroyed when closed: a hidden webview still costs a
            // whole renderer process (~75 MB).

            // Another app (or a second copy of this one) may already own the
            // shortcut; the island still works by hover and click without it,
            // so a taken shortcut must not abort startup.
            if let Err(e) = register_toggle_hotkey(app.handle()) {
                eprintln!("[islet] toggle shortcut {MAIN_SHORTCUT} unavailable: {e}");
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            settings::get_settings,
            settings::set_settings,
            settings::finish_onboarding,
            settings::open_onboarding,
            settings::quit_app,
            volume::volume_step,
            island_window::resize_island,
            island_window::update_hit_bounds,
            island_window::island_memory,
            battery::get_battery_status,
            battery::get_battery_details,
            store::store_get,
            store::store_set,
            system_stats::get_system_stats,
            usage::usage_apps,
            usage::usage_week,
            clipboard::clipboard_list,
            clipboard::clipboard_copy,
            clipboard::clipboard_pin,
            clipboard::clipboard_delete,
            clipboard::clipboard_clear,
            shell::open_url,
            shell::open_path,
            shell::reveal_path,
            shell::start_file_drag,
            shell::pick_screen_color,
            shell::open_ruler,
            shell::close_ruler,
            shell::open_settings,
            media::media_get,
            media::media_control,
            volume::set_volume_osd,
            notifications::notifications_status,
            notifications::notifications_request,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // Screen time keeps the last minute in memory; write it out.
            if let tauri::RunEvent::Exit = event {
                usage::shutdown(app);
            }
        });
}

pub const MAIN_SHORTCUT: &str = "Ctrl+Alt+Space";

/// WebView2 browser arguments for EVERY window. They must be identical:
/// all webviews share one WebView2 environment, and a window asking for
/// different arguments fails to create. Starts with wry's defaults (no
/// mini menu / SmartScreen). `--renderer-process-limit=1`: every window
/// is our own same-origin UI, so they share one renderer instead of each
/// opening (settings, ruler, onboarding) costing another ~50-75 MB.
pub const WEBVIEW_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --renderer-process-limit=1";

// Same footprint as the first-run window, so the two read as one app.
const SETTINGS_W: f64 = ONBOARDING_W;
const SETTINGS_H: f64 = ONBOARDING_H;

/// Creates (or focuses) the settings window. Fixed size; closing it
/// destroys it (and its renderer process) instead of hiding it.
pub fn settings_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.unminimize();
        w.show()?;
        w.set_focus()?;
        return Ok(());
    }
    WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("Settings")
        .additional_browser_args(WEBVIEW_ARGS)
        .inner_size(SETTINGS_W, SETTINGS_H)
        .min_inner_size(SETTINGS_W, SETTINGS_H)
        .max_inner_size(SETTINGS_W, SETTINGS_H)
        .resizable(false)
        .maximizable(false)
        .center()
        .focused(true)
        .build()?;
    Ok(())
}

const ONBOARDING_W: f64 = 900.0;
const ONBOARDING_H: f64 = 660.0;

/// Creates (or focuses) the centered, frameless first-run window.
pub fn onboarding_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window("onboarding") {
        let _ = w.unminimize();
        w.show()?;
        w.set_focus()?;
        return Ok(());
    }
    let window = WebviewWindowBuilder::new(app, "onboarding", WebviewUrl::App("onboarding.html".into()))
        .additional_browser_args(WEBVIEW_ARGS)
        .title("Welcome")
        .inner_size(ONBOARDING_W, ONBOARDING_H)
        // Fixed size: min == max also stops edge-drag resizing on the
        // frameless window, and no maximize means drag-to-top / Win+Up
        // (Aero Snap) can't blow it up to full screen.
        .min_inner_size(ONBOARDING_W, ONBOARDING_H)
        .max_inner_size(ONBOARDING_W, ONBOARDING_H)
        .maximizable(false)
        .center()
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .resizable(false)
        .focused(true)
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::Destroyed = event {
            settings::complete_onboarding(&handle);
        }
    });
    Ok(())
}

fn register_toggle_hotkey(
    app: &tauri::AppHandle,
) -> Result<(), tauri_plugin_global_shortcut::Error> {
    use tauri_plugin_global_shortcut::Shortcut;

    // Ctrl+Alt+Space rather than Alt+Space: Alt+Space is the Windows window
    // menu (and PowerToys Run), so a global grab would break it everywhere.
    let shortcut: Shortcut = MAIN_SHORTCUT.parse().expect("valid shortcut string");
    let app_handle = app.clone();

    app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, event| {
        if event.state() == ShortcutState::Pressed {
            let _ = app_handle.emit_to("island", "island:toggle-hotkey", ());
        }
    })?;

    Ok(())
}
