use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Finish {
    Solid,
    Metal,
    Glass,
    Gradient,
}

// `#[serde(default)]` so settings files written by older builds (without
// theme / onboarding fields) still load instead of resetting everything.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub accent: String,
    pub finish: Finish,
    pub radius_island: u32,
    pub radius_card: u32,
    /// Theme id (see src/lib/tokens.ts THEMES).
    pub theme: String,
    /// Opacity the closed notch dims to when idle (0.3–1.0).
    pub notch_opacity: f64,
    /// Phase 4 taskbar follows the island theme.
    pub sync_taskbar: bool,
    pub onboarding_done: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            accent: "#e8e8e8".into(),
            finish: Finish::Solid,
            radius_island: 28,
            radius_card: 16,
            theme: "graphite".into(),
            notch_opacity: 0.85,
            sync_taskbar: true,
            onboarding_done: false,
        }
    }
}

pub struct SettingsState(pub Mutex<Settings>);

fn settings_path(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_config_dir()
        .expect("app config dir should resolve on Windows");
    fs::create_dir_all(&dir).ok();
    dir.join("settings.json")
}

pub fn load(app: &AppHandle) -> Settings {
    let path = settings_path(app);
    let mut settings: Settings = fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    // The card radius default moved 18 -> 16 with the neutral visual rules;
    // a stored 18 is the old default, not a deliberate choice.
    if settings.radius_card == 18 {
        settings.radius_card = 16;
    }
    settings
}

fn save(app: &AppHandle, settings: &Settings) {
    let path = settings_path(app);
    if let Ok(raw) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, raw);
    }
}

#[tauri::command]
pub fn get_settings(state: tauri::State<SettingsState>) -> Settings {
    state.0.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    state: tauri::State<SettingsState>,
    settings: Settings,
) -> Result<(), String> {
    {
        let mut guard = state.0.lock().unwrap();
        *guard = settings.clone();
    }
    save(&app, &settings);
    // Pushed to every window (island + settings); each applies the merged
    // tokens on receipt. This is the entire cross-window live-theming path.
    app.emit("settings:changed", settings)
        .map_err(|e| e.to_string())
}

/// Marks onboarding done and brings the island in (it animates down from
/// the top edge on `island:intro`). Also runs when the onboarding window
/// is closed early, so the island can never end up hidden for good.
pub fn complete_onboarding(app: &AppHandle) {
    let state = app.state::<SettingsState>();
    let settings = {
        let mut guard = state.0.lock().unwrap();
        if guard.onboarding_done {
            None
        } else {
            guard.onboarding_done = true;
            Some(guard.clone())
        }
    };
    if let Some(settings) = settings {
        save(app, &settings);
        let _ = app.emit("settings:changed", settings);
    }
    if let Some(island) = app.get_webview_window("island") {
        if !island.is_visible().unwrap_or(true) {
            let _ = island.show();
            let _ = app.emit_to("island", "island:intro", ());
        }
    }
}

#[tauri::command]
pub fn finish_onboarding(app: AppHandle) -> Result<(), String> {
    complete_onboarding(&app);
    if let Some(w) = app.get_webview_window("onboarding") {
        let _ = w.close();
    }
    Ok(())
}

/// "Re-run setup" from Settings > Appearance. Async on purpose: creating a
/// webview from a sync command invoked by another webview can stall
/// WebView2 on Windows (the new window stays blank).
#[tauri::command]
pub async fn open_onboarding(app: AppHandle) -> Result<(), String> {
    crate::onboarding_window(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
