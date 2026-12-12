// Volume OSD replacement.
//
// Windows 11 offers no API to hide its volume flyout; it's drawn by the
// shell in response to the volume *keys*. So instead of hiding it we stop
// it from being triggered: a low-level keyboard hook swallows only
// VK_VOLUME_UP / VK_VOLUME_DOWN / VK_VOLUME_MUTE, applies the change
// ourselves through IAudioEndpointVolume (same 2% steps Windows uses), and
// emits `osd:volume` for the island to show.
//
// Trade-offs, and why it's opt-in (toggle in the island settings):
// * A WH_KEYBOARD_LL hook sees every keystroke system-wide. We only look
//   at the virtual-key code and return immediately; nothing is stored.
//   Still, some anti-cheat / security tools flag LL hooks.
// * Windows unhooks a hook that takes longer than ~300 ms, so the hook
//   proc only posts to a channel; the COM work happens on another thread.
// * Volume changed by other means (mixer slider, app) doesn't show our
//   OSD — the same as Windows, which also only reacts to the keys.
// The hook only exists while the feature is enabled; disabling it removes
// the hook entirely, restoring stock behavior.

use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_QUIT, WM_SYSKEYDOWN,
};

#[derive(Clone, Copy)]
enum Key {
    Up,
    Down,
    Mute,
}

#[derive(Clone, Serialize)]
struct VolumeChanged {
    level: u32,
    muted: bool,
}

static APP: OnceLock<AppHandle> = OnceLock::new();
static AUDIO_TX: OnceLock<Mutex<Sender<Key>>> = OnceLock::new();
/// Thread id of the hook thread while the hook is installed, else 0.
static HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
static HOOK_RUNNING: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let key = match kb.vkCode as u16 {
            v if v == VK_VOLUME_UP.0 => Some(Key::Up),
            v if v == VK_VOLUME_DOWN.0 => Some(Key::Down),
            v if v == VK_VOLUME_MUTE.0 => Some(Key::Mute),
            _ => None,
        };
        // Leave injected keys (e.g. from macro tools / our own SendInput
        // users) alone so they keep their stock behavior.
        if let Some(key) = key {
            if kb.flags.0 & LLKHF_INJECTED.0 == 0 {
                let msg = wparam.0 as u32;
                if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                    if let Some(tx) = AUDIO_TX.get() {
                        let _ = tx.lock().unwrap().send(key);
                    }
                }
                // Swallow both down and up so the shell never sees them.
                return LRESULT(1);
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

fn endpoint() -> windows::core::Result<IAudioEndpointVolume> {
    unsafe {
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        // Re-resolved on every key press so switching output devices
        // (headphones <-> speakers) just works.
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
    }
}

fn apply(key: Key) -> windows::core::Result<VolumeChanged> {
    let vol = endpoint()?;
    unsafe {
        match key {
            Key::Up => {
                // Like Windows: volume-up also unmutes.
                if vol.GetMute()?.as_bool() {
                    vol.SetMute(false, std::ptr::null())?;
                }
                vol.VolumeStepUp(std::ptr::null())?;
            }
            Key::Down => vol.VolumeStepDown(std::ptr::null())?,
            Key::Mute => {
                let muted = vol.GetMute()?.as_bool();
                vol.SetMute(!muted, std::ptr::null())?;
            }
        }
        Ok(VolumeChanged {
            level: (vol.GetMasterVolumeLevelScalar()? * 100.0).round() as u32,
            muted: vol.GetMute()?.as_bool(),
        })
    }
}

pub fn start(app: &AppHandle) {
    let _ = APP.set(app.clone());
    let (tx, rx) = channel::<Key>();
    let _ = AUDIO_TX.set(Mutex::new(tx));
    std::thread::Builder::new()
        .name("volume-audio".into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            while let Ok(key) = rx.recv() {
                match apply(key) {
                    Ok(state) => {
                        if let Some(app) = APP.get() {
                            let _ = app.emit("osd:volume", state);
                        }
                    }
                    Err(e) => eprintln!("[volume] {e}"),
                }
            }
        })
        .expect("spawn volume audio thread");
}

fn install_hook() {
    // One hook thread at most, even if toggled on twice in quick succession.
    if HOOK_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::Builder::new()
        .name("volume-key-hook".into())
        .spawn(|| unsafe {
            let Ok(hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0) else {
                eprintln!("[volume] SetWindowsHookExW failed");
                HOOK_RUNNING.store(false, Ordering::SeqCst);
                return;
            };
            HOOK_THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
            // LL hooks are called through this thread's message loop.
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                DispatchMessageW(&msg);
            }
            let _ = UnhookWindowsHookEx(hook);
            HOOK_THREAD.store(0, Ordering::SeqCst);
            HOOK_RUNNING.store(false, Ordering::SeqCst);
        })
        .expect("spawn volume hook thread");
}

fn remove_hook() {
    let id = HOOK_THREAD.load(Ordering::SeqCst);
    if id != 0 {
        unsafe {
            let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

#[tauri::command]
pub fn set_volume_osd(enabled: bool) {
    if enabled {
        install_hook();
    } else {
        remove_hook();
    }
}

/// One volume step from the notch (scroll wheel). Goes through the same
/// worker as the keys, so it also emits `osd:volume` for feedback.
#[tauri::command]
pub fn volume_step(up: bool) {
    if let Some(tx) = AUDIO_TX.get() {
        let _ = tx.lock().unwrap().send(if up { Key::Up } else { Key::Down });
    }
}
