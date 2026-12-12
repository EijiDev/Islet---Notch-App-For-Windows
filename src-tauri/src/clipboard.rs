// Clipboard history (text + images) with pinning.
//
// Event-driven: a message-only window on its own thread registers with
// AddClipboardFormatListener and wakes only on WM_CLIPBOARDUPDATE. No
// polling, so it costs nothing between copies.
//
// Privacy: password managers mark their copies with the
// "ExcludeClipboardContentFromMonitorProcessing" format or with
// "CanIncludeInClipboardHistory" = 0 (the same contract Windows' own
// Win+V history honors). Those copies are never recorded.
//
// Copied http(s) URLs are also forwarded to the Links tab's "recently
// copied" list (store key `links.captured`).

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter, Manager};
use windows::core::w;
use windows::Win32::Foundation::{HGLOBAL, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, GetClipboardData, IsClipboardFormatAvailable,
    OpenClipboard, RegisterClipboardFormatW,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW, HWND_MESSAGE,
    MSG, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLIPBOARDUPDATE, WNDCLASSW,
};

const MAX_UNPINNED: usize = 50;
const MAX_TEXT_CHARS: usize = 100_000;
const MAX_CAPTURED_LINKS: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipEntry {
    id: u64,
    kind: String, // "text" | "image"
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    thumb: Option<String>, // data: URL, small PNG
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    pinned: bool,
    ts: i64,
    hash: u64,
}

pub struct ClipState(Mutex<Vec<ClipEntry>>);

static APP: OnceLock<AppHandle> = OnceLock::new();
// Set right before we write to the clipboard ourselves so the resulting
// WM_CLIPBOARDUPDATE doesn't re-add (and re-order) the entry.
static SKIP_NEXT: AtomicBool = AtomicBool::new(false);

fn clip_dir(app: &AppHandle) -> PathBuf {
    let dir = crate::store::data_dir(app).join("clipboard");
    fs::create_dir_all(dir.join("img")).ok();
    dir
}

fn image_path(app: &AppHandle, id: u64) -> PathBuf {
    clip_dir(app).join("img").join(format!("{id}.png"))
}

fn save_history(app: &AppHandle, list: &[ClipEntry]) {
    if let Ok(raw) = serde_json::to_string(list) {
        let path = clip_dir(app).join("history.json");
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, raw).is_ok() {
            let _ = fs::rename(tmp, path);
        }
    }
}

fn load_history(app: &AppHandle) -> Vec<ClipEntry> {
    fs::read_to_string(clip_dir(app).join("history.json"))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

/// True if the current clipboard content asked not to be recorded.
unsafe fn excluded_by_owner(hwnd: HWND) -> bool {
    let exclude = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
    if exclude != 0 && IsClipboardFormatAvailable(exclude).is_ok() {
        return true;
    }
    let can_include = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
    if can_include == 0 || IsClipboardFormatAvailable(can_include).is_err() {
        return false;
    }
    if OpenClipboard(hwnd).is_err() {
        // Can't verify — err on the side of not recording.
        return true;
    }
    let mut excluded = false;
    if let Ok(handle) = GetClipboardData(can_include) {
        let global = HGLOBAL(handle.0);
        let ptr = GlobalLock(global) as *const u32;
        if !ptr.is_null() {
            excluded = *ptr == 0;
            let _ = GlobalUnlock(global);
        }
    }
    let _ = CloseClipboard();
    excluded
}

fn with_retry<T>(mut f: impl FnMut() -> Option<T>) -> Option<T> {
    // Another app may still hold the clipboard open right after it
    // signals the update; a few short retries cover that window.
    for _ in 0..4 {
        if let Some(v) = f() {
            return Some(v);
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    None
}

fn next_id(list: &[ClipEntry]) -> u64 {
    let now = chrono::Local::now().timestamp_millis() as u64;
    let max = list.iter().map(|e| e.id).max().unwrap_or(0);
    now.max(max + 1)
}

fn capture(app: &AppHandle) {
    let mut clipboard = match arboard::Clipboard::new() {
        Ok(c) => c,
        Err(_) => return,
    };

    let text = with_retry(|| clipboard.get_text().ok()).filter(|t| !t.trim().is_empty());

    let state = app.state::<ClipState>();
    let ts = chrono::Local::now().timestamp_millis();

    let entry = if let Some(text) = text {
        if text.chars().count() > MAX_TEXT_CHARS {
            return;
        }
        capture_link(app, &text);
        let hash = hash_bytes(text.as_bytes());
        let list = state.0.lock().unwrap();
        ClipEntry {
            id: next_id(&list),
            kind: "text".into(),
            text: Some(text),
            thumb: None,
            width: 0,
            height: 0,
            pinned: false,
            ts,
            hash,
        }
    } else if let Some(img) = with_retry(|| clipboard.get_image().ok()) {
        let hash = hash_bytes(&img.bytes);
        let Some(rgba) =
            image::RgbaImage::from_raw(img.width as u32, img.height as u32, img.bytes.into_owned())
        else {
            return;
        };
        let id = next_id(&state.0.lock().unwrap());
        if rgba.save(image_path(app, id)).is_err() {
            return;
        }
        let thumb = image::DynamicImage::ImageRgba8(rgba.clone()).thumbnail(240, 160);
        let mut png = Vec::new();
        if thumb
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .is_err()
        {
            return;
        }
        ClipEntry {
            id,
            kind: "image".into(),
            text: None,
            thumb: Some(format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(png)
            )),
            width: rgba.width(),
            height: rgba.height(),
            pinned: false,
            ts,
            hash,
        }
    } else {
        return;
    };

    let mut list = state.0.lock().unwrap();
    // Re-copying something already in history moves it to the top
    // (keeping its pin) instead of duplicating it.
    let mut entry = entry;
    if let Some(pos) = list.iter().position(|e| e.hash == entry.hash && e.kind == entry.kind) {
        let old = list.remove(pos);
        entry.pinned = old.pinned;
        if old.kind == "image" {
            let _ = fs::remove_file(image_path(app, old.id));
        }
    }
    list.insert(0, entry);
    prune(app, &mut list);
    save_history(app, &list);
    drop(list);
    let _ = app.emit("clipboard:changed", ());
}

fn prune(app: &AppHandle, list: &mut Vec<ClipEntry>) {
    let mut unpinned = 0;
    list.retain(|e| {
        if e.pinned {
            return true;
        }
        unpinned += 1;
        if unpinned > MAX_UNPINNED {
            if e.kind == "image" {
                let _ = fs::remove_file(image_path(app, e.id));
            }
            false
        } else {
            true
        }
    });
}

fn capture_link(app: &AppHandle, text: &str) {
    let url = text.trim();
    let is_url = (url.starts_with("https://") || url.starts_with("http://"))
        && url.len() < 2048
        && !url.contains(char::is_whitespace);
    if !is_url {
        return;
    }
    let mut list: Vec<Value> = crate::store::read(app, "links.captured")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    list.retain(|v| v.get("url").and_then(Value::as_str) != Some(url));
    list.insert(0, json!({ "url": url, "ts": chrono::Local::now().timestamp_millis() }));
    list.truncate(MAX_CAPTURED_LINKS);
    if crate::store::write(app, "links.captured", &Value::Array(list)).is_ok() {
        let _ = app.emit("links:captured", ());
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_CLIPBOARDUPDATE {
        if SKIP_NEXT.swap(false, Ordering::SeqCst) {
            return LRESULT(0);
        }
        if let Some(app) = APP.get() {
            if !excluded_by_owner(hwnd) {
                capture(app);
            }
        }
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

pub fn start(app: &AppHandle) {
    app.manage(ClipState(Mutex::new(load_history(app))));
    let _ = APP.set(app.clone());

    std::thread::Builder::new()
        .name("clipboard-listener".into())
        .spawn(|| unsafe {
            let Ok(module) = GetModuleHandleW(None) else { return };
            let class = w!("IslandClipboardListener");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: module.into(),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let Ok(hwnd) = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                w!(""),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                None,
                module,
                None,
            ) else {
                return;
            };
            if AddClipboardFormatListener(hwnd).is_err() {
                return;
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
                DispatchMessageW(&msg);
            }
        })
        .expect("spawn clipboard listener");
}

#[tauri::command]
pub fn clipboard_list(state: tauri::State<ClipState>) -> Vec<ClipEntry> {
    state.0.lock().unwrap().clone()
}

#[tauri::command]
pub fn clipboard_copy(app: AppHandle, state: tauri::State<ClipState>, id: u64) -> Result<(), String> {
    let entry = state
        .0
        .lock()
        .unwrap()
        .iter()
        .find(|e| e.id == id)
        .cloned()
        .ok_or("entry not found")?;
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    SKIP_NEXT.store(true, Ordering::SeqCst);
    let result = if entry.kind == "image" {
        let img = image::open(image_path(&app, id))
            .map_err(|e| e.to_string())?
            .to_rgba8();
        clipboard.set_image(arboard::ImageData {
            width: img.width() as usize,
            height: img.height() as usize,
            bytes: Cow::Owned(img.into_raw()),
        })
    } else {
        clipboard.set_text(entry.text.unwrap_or_default())
    };
    result.map_err(|e| {
        SKIP_NEXT.store(false, Ordering::SeqCst);
        e.to_string()
    })
}

#[tauri::command]
pub fn clipboard_pin(
    app: AppHandle,
    state: tauri::State<ClipState>,
    id: u64,
    pinned: bool,
) -> Result<(), String> {
    let mut list = state.0.lock().unwrap();
    if let Some(e) = list.iter_mut().find(|e| e.id == id) {
        e.pinned = pinned;
    }
    prune(&app, &mut list);
    save_history(&app, &list);
    drop(list);
    app.emit("clipboard:changed", ()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clipboard_delete(app: AppHandle, state: tauri::State<ClipState>, id: u64) -> Result<(), String> {
    let mut list = state.0.lock().unwrap();
    if let Some(pos) = list.iter().position(|e| e.id == id) {
        let old = list.remove(pos);
        if old.kind == "image" {
            let _ = fs::remove_file(image_path(&app, old.id));
        }
    }
    save_history(&app, &list);
    drop(list);
    app.emit("clipboard:changed", ()).map_err(|e| e.to_string())
}

/// Clears everything that isn't pinned.
#[tauri::command]
pub fn clipboard_clear(app: AppHandle, state: tauri::State<ClipState>) -> Result<(), String> {
    let mut list = state.0.lock().unwrap();
    list.retain(|e| {
        if !e.pinned && e.kind == "image" {
            let _ = fs::remove_file(image_path(&app, e.id));
        }
        e.pinned
    });
    save_history(&app, &list);
    drop(list);
    app.emit("clipboard:changed", ()).map_err(|e| e.to_string())
}
