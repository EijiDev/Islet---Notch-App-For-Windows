// Who owns a window, what it's called, and what its icon looks like.
//
// Identity: an app is its AppUserModelID when it has one (Store/packaged
// apps, which also covers ones hosted in ApplicationFrameHost.exe), else
// its exe path. Names come from the shell for packaged apps (the same
// name the Start menu shows) and from the exe's FileDescription
// otherwise, falling back to the exe name.
//
// Icons: IShellItemImageFactory at 48 px. For packaged apps it's asked
// for the "shell:AppsFolder\<AUMID>" item, which makes the shell resolve
// the package logo from the AppX manifest (picking the right scale and
// contrast asset) — the same logo the Start menu uses. Icons are cached
// as PNGs keyed by exe path + modified time and served to the frontend
// through Tauri's asset protocol.

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;
use tauri::{AppHandle, Emitter};
use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM, SIZE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::{
    IShellItem, IShellItemImageFactory, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY,
    SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetClassNameW, GetWindowThreadProcessId,
};

#[derive(Debug, Clone)]
pub struct AppIdentity {
    /// AUMID for packaged apps, else the lowercased exe path.
    pub key: String,
    pub name: String,
    pub exe: Option<String>,
    pub aumid: Option<String>,
}

/// Shell UI and system hosts that aren't "using an app".
const IGNORED: &[&str] = &[
    "lockapp",
    "logonui",
    "shellexperiencehost",
    "startmenuexperiencehost",
    "searchhost",
    "searchapp",
    "textinputhost",
    "screenclippinghost",
    "dwm",
    "csrss",
    "winlogon",
    "consent",
];

fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

fn process_aumid(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let err = GetApplicationUserModelId(process, &mut len, PWSTR(buf.as_mut_ptr()));
        let _ = CloseHandle(process);
        // ERROR_SUCCESS; unpackaged processes return APPMODEL_ERROR_NO_APPLICATION.
        if err.0 != 0 || len == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]))
    }
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

/// ApplicationFrameHost owns the frame of every UWP window; the app's own
/// process owns a child CoreWindow. Find that child's process.
fn uwp_child_pid(frame: HWND, host_pid: u32) -> Option<u32> {
    struct Search {
        host: u32,
        found: u32,
    }
    unsafe extern "system" fn visit(child: HWND, lparam: LPARAM) -> BOOL {
        let search = &mut *(lparam.0 as *mut Search);
        let mut pid = 0u32;
        GetWindowThreadProcessId(child, Some(&mut pid));
        if pid != 0 && pid != search.host {
            search.found = pid;
            return BOOL(0); // stop
        }
        BOOL(1)
    }
    let mut search = Search { host: host_pid, found: 0 };
    unsafe {
        let _ = EnumChildWindows(frame, Some(visit), LPARAM(&mut search as *mut Search as isize));
    }
    (search.found != 0).then_some(search.found)
}

fn stem_of(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Resolves the app behind a top-level window, or None for windows that
/// shouldn't count (our own windows, the desktop/taskbar, shell UI).
pub fn resolve_window(hwnd: HWND) -> Option<AppIdentity> {
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 || pid == std::process::id() {
        return None; // the island / taskbar itself
    }
    let mut exe = process_path(pid)?;
    let mut stem = stem_of(&exe).to_ascii_lowercase();

    if stem == "applicationframehost" {
        pid = uwp_child_pid(hwnd, pid)?;
        exe = process_path(pid)?;
        stem = stem_of(&exe).to_ascii_lowercase();
    }
    if IGNORED.contains(&stem.as_str()) {
        return None;
    }
    // explorer.exe is also the desktop, taskbar and tray: only File
    // Explorer windows count.
    if stem == "explorer" && class_name(hwnd) != "CabinetWClass" {
        return None;
    }

    let aumid = process_aumid(pid);
    let key = aumid.clone().unwrap_or_else(|| exe.to_ascii_lowercase());
    let name = name_for(&key, &exe, aumid.as_deref());
    Some(AppIdentity { key, name, exe: Some(exe), aumid })
}

static NAMES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn name_for(key: &str, exe: &str, aumid: Option<&str>) -> String {
    let cache = NAMES.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(n) = cache.lock().unwrap().get(key) {
        return n.clone();
    }
    let name = aumid
        .and_then(shell_display_name)
        .or_else(|| file_description(exe))
        .map(|n| tidy_name(&n, exe))
        .unwrap_or_else(|| fallback_name(exe));
    cache.lock().unwrap().insert(key.to_string(), name.clone());
    name
}

fn tidy_name(name: &str, exe: &str) -> String {
    let stem = stem_of(exe).to_ascii_lowercase();
    match stem.as_str() {
        // FileDescription says "Windows Explorer"; the window is File Explorer.
        "explorer" => "File Explorer".into(),
        _ => name.trim().to_string(),
    }
}

fn fallback_name(exe: &str) -> String {
    let stem = stem_of(exe);
    let mut c = stem.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => "Unknown app".into(),
    }
}

/// Start-menu name of a packaged app. Needs COM on the calling thread.
fn shell_display_name(aumid: &str) -> Option<String> {
    unsafe {
        let path = HSTRING::from(format!("shell:AppsFolder\\{aumid}"));
        let item: IShellItem = SHCreateItemFromParsingName(&path, None).ok()?;
        let raw = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let name = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const c_void));
        name.filter(|n| !n.is_empty() && !n.contains('!'))
    }
}

/// The exe's FileDescription ("Google Chrome", "Visual Studio Code").
fn file_description(exe: &str) -> Option<String> {
    unsafe {
        let path = HSTRING::from(exe);
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, 0, size, data.as_mut_ptr() as *mut c_void).ok()?;

        let mut ptr: *mut c_void = std::ptr::null_mut();
        let mut len = 0u32;
        let mut blocks = Vec::new();
        if VerQueryValueW(data.as_ptr() as *const c_void, w!("\\VarFileInfo\\Translation"), &mut ptr, &mut len)
            .as_bool()
            && len >= 4
        {
            let pair = ptr as *const u16;
            blocks.push(format!("{:04x}{:04x}", *pair, *pair.add(1)));
        }
        blocks.extend(["040904b0".to_string(), "040904e4".to_string(), "000004b0".to_string()]);

        for block in blocks {
            let query = HSTRING::from(format!("\\StringFileInfo\\{block}\\FileDescription"));
            let mut ptr: *mut c_void = std::ptr::null_mut();
            let mut len = 0u32;
            if VerQueryValueW(data.as_ptr() as *const c_void, PCWSTR(query.as_ptr()), &mut ptr, &mut len).as_bool()
                && len > 1
            {
                let chars = std::slice::from_raw_parts(ptr as *const u16, len as usize);
                let text = String::from_utf16_lossy(chars).trim_end_matches('\0').trim().to_string();
                if !text.is_empty() {
                    return Some(text);
                }
            }
        }
        None
    }
}

// --- icons -------------------------------------------------------------------------

const ICON_PX: i32 = 48;

struct IconJob {
    parse_name: String,
    out: PathBuf,
}

static ICON_TX: OnceLock<Mutex<Sender<IconJob>>> = OnceLock::new();
static PENDING: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();

fn icon_dir(app: &AppHandle) -> PathBuf {
    let dir = crate::store::data_dir(app).join("icons");
    fs::create_dir_all(&dir).ok();
    dir
}

/// FNV-1a: stable across Rust versions (DefaultHasher isn't), so cache
/// file names survive toolchain updates.
fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Cached icon path for an app, or None while it's being extracted (an
/// `usage:icons` event follows once it's ready) or if it has no exe.
pub fn icon_for(app: &AppHandle, exe: Option<&str>, aumid: Option<&str>) -> Option<String> {
    let exe = exe?;
    let mtime = fs::metadata(exe)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let id = format!("{}|{}|{mtime}", exe.to_ascii_lowercase(), aumid.unwrap_or(""));
    let out = icon_dir(app).join(format!("{:016x}.png", fnv(&id)));
    if out.exists() {
        return Some(out.to_string_lossy().to_string());
    }
    let pending = PENDING.get_or_init(|| Mutex::new(HashSet::new()));
    if pending.lock().unwrap().insert(out.clone()) {
        let parse_name = match aumid {
            Some(a) => format!("shell:AppsFolder\\{a}"),
            None => exe.to_string(),
        };
        if let Some(tx) = ICON_TX.get() {
            let _ = tx.lock().unwrap().send(IconJob { parse_name, out });
        }
    }
    None
}

/// One background thread extracts icons (shell calls can be slow on a
/// cold cache and must not stall the tracker or an IPC call).
pub fn start_icon_worker(app: &AppHandle) {
    let (tx, rx) = channel::<IconJob>();
    let _ = ICON_TX.set(Mutex::new(tx));
    let app = app.clone();
    std::thread::Builder::new()
        .name("app-icons".into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            for job in rx {
                if !extract_icon(&job.parse_name, &job.out) {
                    eprintln!("[icons] no icon for {}", job.parse_name);
                }
                // Done either way: on failure the UI keeps its letter tile.
                let _ = app.emit("usage:icons", ());
            }
        })
        .expect("spawn icon worker");
}

fn extract_icon(parse_name: &str, out: &Path) -> bool {
    unsafe {
        let path = HSTRING::from(parse_name);
        let Ok(factory) = SHCreateItemFromParsingName::<_, _, IShellItemImageFactory>(&path, None) else {
            return false;
        };
        let Ok(hbmp) = factory.GetImage(SIZE { cx: ICON_PX, cy: ICON_PX }, SIIGBF_ICONONLY) else {
            return false;
        };
        let obj = HGDIOBJ(hbmp.0);
        let mut bm = BITMAP::default();
        if GetObjectW(obj, std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut c_void)) == 0 {
            let _ = DeleteObject(obj);
            return false;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(dc, hbmp, 0, h as u32, Some(px.as_mut_ptr() as *mut c_void), &mut info, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(obj);
        if lines == 0 {
            return false;
        }

        // BGRA premultiplied -> RGBA straight. Legacy icons without an
        // alpha channel come back fully transparent: make them opaque.
        let has_alpha = px.chunks_exact(4).any(|p| p[3] != 0);
        for p in px.chunks_exact_mut(4) {
            let (b, g, r) = (p[0], p[1], p[2]);
            let a = if has_alpha { p[3] } else { 255 };
            let un = |c: u8| if a == 0 || a == 255 { c } else { ((c as u32 * 255) / a as u32).min(255) as u8 };
            p[0] = un(r);
            p[1] = un(g);
            p[2] = un(b);
            p[3] = a;
        }
        let tmp = out.with_extension("tmp");
        let ok = image::save_buffer_with_format(&tmp, &px, w as u32, h as u32, image::ExtendedColorType::Rgba8, image::ImageFormat::Png)
            .is_ok();
        ok && fs::rename(&tmp, out).is_ok()
    }
}
