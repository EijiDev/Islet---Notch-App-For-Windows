// Tiny key -> JSON-file store shared by every widget (notes, links, tab
// layout, timers, world clocks, weather location, ...).
//
// One file per key instead of one big document: widgets write
// independently and often (notes autosave), and per-key files mean a
// write never has to re-serialize unrelated state or contend on a lock
// held by another widget. Writes go to a temp file and are renamed into
// place so a crash mid-write can't leave a truncated JSON file behind.

use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 64
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

pub fn data_dir(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_data_dir()
        .expect("app data dir should resolve on Windows");
    fs::create_dir_all(&dir).ok();
    dir
}

fn key_path(app: &AppHandle, key: &str) -> PathBuf {
    let dir = data_dir(app).join("store");
    fs::create_dir_all(&dir).ok();
    dir.join(format!("{key}.json"))
}

pub fn read(app: &AppHandle, key: &str) -> Option<Value> {
    if !valid_key(key) {
        return None;
    }
    let raw = fs::read_to_string(key_path(app, key)).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn write(app: &AppHandle, key: &str, value: &Value) -> Result<(), String> {
    if !valid_key(key) {
        return Err(format!("invalid store key: {key}"));
    }
    let path = key_path(app, key);
    let tmp = path.with_extension("json.tmp");
    let raw = serde_json::to_string(value).map_err(|e| e.to_string())?;
    fs::write(&tmp, raw).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn store_get(app: AppHandle, key: String) -> Option<Value> {
    read(&app, &key)
}

/// Writes the key and tells every window, so a value edited in one
/// window (e.g. activity toggles in Settings) is picked up by the others.
#[tauri::command]
pub fn store_set(app: AppHandle, key: String, value: Value) -> Result<(), String> {
    write(&app, &key, &value)?;
    let _ = app.emit("store:changed", serde_json::json!({ "key": key }));
    Ok(())
}
