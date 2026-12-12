// "Now playing" via GlobalSystemMediaTransportControlsSessionManager —
// the same source the Windows volume flyout uses, so it covers Spotify,
// browsers, Media Player, etc. without per-app integrations.
//
// One worker thread owns every WinRT object. Session/manager events only
// post a `Refresh` into its channel; the worker debounces them (apps fire
// MediaProperties + PlaybackInfo + Timeline in a burst on track change),
// re-reads the current session and emits `media:changed` only when the
// state actually differs. Tauri commands post `Control` messages to the
// same channel, so no WinRT object ever crosses threads.
//
// Playback position is sent with its LastUpdatedTime; the frontend
// extrapolates while playing instead of us polling the timeline.

use serde::Serialize;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as SessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Media::MediaPlaybackAutoRepeatMode as RepeatMode;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    active: bool,
    app: String,
    title: String,
    artist: String,
    album: String,
    playing: bool,
    position_ms: i64,
    duration_ms: i64,
    /// Unix ms at which `position_ms` was sampled by the source app.
    updated_at: i64,
    art: Option<String>,
    can_prev: bool,
    can_next: bool,
    /// Whether the source app lets us change shuffle, repeat, position.
    can_shuffle: bool,
    can_repeat: bool,
    can_seek: bool,
    shuffle: bool,
    /// "none" | "track" | "list"
    repeat: &'static str,
    /// Source app (AUMID or exe name), for screen time's "media playing
    /// in the foreground app" check. Not sent to the frontend.
    #[serde(skip)]
    source: String,
}

enum Msg {
    Refresh,
    Control(String),
}

pub struct MediaHub {
    state: Mutex<MediaState>,
    tx: Mutex<Sender<Msg>>,
}

// 100-ns ticks between 1601-01-01 and 1970-01-01.
const EPOCH_DIFF_TICKS: i64 = 116_444_736_000_000_000;

fn friendly_app(aumid: &str) -> String {
    let lower = aumid.to_ascii_lowercase();
    let known = [
        ("spotify", "Spotify"),
        ("chrome", "Chrome"),
        ("msedge", "Edge"),
        ("firefox", "Firefox"),
        ("zunemusic", "Media Player"),
        ("vlc", "VLC"),
        ("brave", "Brave"),
        ("opera", "Opera"),
    ];
    for (needle, name) in known {
        if lower.contains(needle) {
            return name.into();
        }
    }
    // "Company.App_hash!App" or "C:\path\app.exe" -> "App"
    aumid
        .rsplit(['\\', '!'])
        .next()
        .unwrap_or(aumid)
        .trim_end_matches(".exe")
        .split('_')
        .next()
        .unwrap_or(aumid)
        .rsplit('.')
        .next()
        .unwrap_or(aumid)
        .to_string()
}

struct ArtCache {
    key: String,
    art: Option<String>,
}

fn read_session(session: &Session, cache: &mut ArtCache) -> windows::core::Result<MediaState> {
    let props = session.TryGetMediaPropertiesAsync()?.get()?;
    let playback = session.GetPlaybackInfo()?;
    let timeline = session.GetTimelineProperties()?;
    let controls = playback.Controls()?;

    let aumid = session.SourceAppUserModelId()?.to_string();
    let title = props.Title()?.to_string();
    let artist = props.Artist()?.to_string();

    let key = format!("{aumid}|{title}|{artist}");
    if key != cache.key {
        cache.key = key;
        cache.art = props
            .Thumbnail()
            .ok()
            .and_then(|r| crate::winrt_util::image_ref_to_data_url(&r, 160));
    }

    let start = timeline.StartTime()?.Duration;
    let end = timeline.EndTime()?.Duration;
    let pos = timeline.Position()?.Duration;
    let updated = timeline.LastUpdatedTime()?.UniversalTime;

    Ok(MediaState {
        active: true,
        app: friendly_app(&aumid),
        source: aumid.clone(),
        title,
        artist,
        album: props.AlbumTitle()?.to_string(),
        playing: playback.PlaybackStatus()? == PlaybackStatus::Playing,
        position_ms: (pos - start).max(0) / 10_000,
        duration_ms: (end - start).max(0) / 10_000,
        updated_at: (updated - EPOCH_DIFF_TICKS) / 10_000,
        art: cache.art.clone(),
        can_prev: controls.IsPreviousEnabled()?,
        can_next: controls.IsNextEnabled()?,
        can_shuffle: controls.IsShuffleEnabled()?,
        can_repeat: controls.IsRepeatEnabled()?,
        can_seek: controls.IsPlaybackPositionEnabled()?,
        // Both are optional (null when the app doesn't report them).
        shuffle: playback.IsShuffleActive().and_then(|r| r.Value()).unwrap_or(false),
        repeat: match playback.AutoRepeatMode().and_then(|r| r.Value()) {
            Ok(RepeatMode::Track) => "track",
            Ok(RepeatMode::List) => "list",
            _ => "none",
        },
    })
}

fn control(manager: &SessionManager, action: &str) -> windows::core::Result<()> {
    let session = manager.GetCurrentSession()?;
    let playback = session.GetPlaybackInfo()?;
    let _ = match action {
        "toggle" => session.TryTogglePlayPauseAsync()?.get()?,
        "next" => session.TrySkipNextAsync()?.get()?,
        "prev" => session.TrySkipPreviousAsync()?.get()?,
        "shuffle" => {
            let on = playback.IsShuffleActive().and_then(|r| r.Value()).unwrap_or(false);
            session.TryChangeShuffleActiveAsync(!on)?.get()?
        }
        // Same cycle as Spotify: off -> all -> one -> off.
        "repeat" => {
            let next = match playback.AutoRepeatMode().and_then(|r| r.Value()) {
                Ok(RepeatMode::List) => RepeatMode::Track,
                Ok(RepeatMode::Track) => RepeatMode::None,
                _ => RepeatMode::List,
            };
            session.TryChangeAutoRepeatModeAsync(next)?.get()?
        }
        _ => match action.strip_prefix("seek:").and_then(|ms| ms.parse::<i64>().ok()) {
            Some(ms) => {
                let start = session.GetTimelineProperties()?.StartTime()?.Duration;
                session.TryChangePlaybackPositionAsync(start + ms.max(0) * 10_000)?.get()?
            }
            None => false,
        },
    };
    Ok(())
}

fn run(app: AppHandle, tx: Sender<Msg>, rx: std::sync::mpsc::Receiver<Msg>) -> windows::core::Result<()> {
    let manager = SessionManager::RequestAsync()?.get()?;

    let t = tx.clone();
    manager.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Msg::Refresh);
        Ok(())
    }))?;
    let t = tx.clone();
    manager.SessionsChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Msg::Refresh);
        Ok(())
    }))?;

    let mut tracked: Option<Session> = None;
    let mut unsubscribe: Vec<Box<dyn FnOnce()>> = Vec::new();
    let mut cache = ArtCache { key: String::new(), art: None };
    let mut pending = vec![Msg::Refresh];

    loop {
        let mut refresh = false;
        for msg in pending.drain(..) {
            match msg {
                Msg::Refresh => refresh = true,
                Msg::Control(action) => {
                    let _ = control(&manager, &action);
                    refresh = true;
                }
            }
        }

        if refresh {
            let current = manager.GetCurrentSession().ok();

            if current != tracked {
                for f in unsubscribe.drain(..) {
                    f();
                }
                if let Some(s) = &current {
                    // Each event has its own args type, so the handler is
                    // stamped out per event rather than shared.
                    macro_rules! watch {
                        ($add:ident, $remove:ident) => {{
                            let t = tx.clone();
                            let handler = TypedEventHandler::new(move |_, _| {
                                let _ = t.send(Msg::Refresh);
                                Ok(())
                            });
                            if let Ok(tok) = s.$add(&handler) {
                                let s = s.clone();
                                unsubscribe.push(Box::new(move || {
                                    let _ = s.$remove(tok);
                                }));
                            }
                        }};
                    }
                    watch!(MediaPropertiesChanged, RemoveMediaPropertiesChanged);
                    watch!(PlaybackInfoChanged, RemovePlaybackInfoChanged);
                    watch!(TimelinePropertiesChanged, RemoveTimelinePropertiesChanged);
                }
                tracked = current.clone();
            }

            let next = current
                .as_ref()
                .and_then(|s| read_session(s, &mut cache).ok())
                .unwrap_or_default();

            let hub = app.state::<MediaHub>();
            let mut state = hub.state.lock().unwrap();
            if *state != next {
                *state = next.clone();
                drop(state);
                let _ = app.emit("media:changed", next);
            }
        }

        // Block for the next message, then soak up the rest of a burst.
        match rx.recv() {
            Ok(msg) => pending.push(msg),
            Err(_) => return Ok(()),
        }
        loop {
            match rx.recv_timeout(Duration::from_millis(120)) {
                Ok(msg) => pending.push(msg),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
    }
}

pub fn start(app: &AppHandle) {
    let (tx, rx) = channel();
    app.manage(MediaHub {
        state: Mutex::new(MediaState::default()),
        tx: Mutex::new(tx.clone()),
    });
    let app = app.clone();
    std::thread::Builder::new()
        .name("media-sessions".into())
        .spawn(move || {
            if let Err(e) = run(app, tx, rx) {
                eprintln!("[media] session manager unavailable: {e}");
            }
        })
        .expect("spawn media thread");
}

impl MediaHub {
    /// The source app of the media that is playing right now, if any.
    pub fn playing_source(&self) -> Option<String> {
        let s = self.state.lock().unwrap();
        (s.active && s.playing).then(|| s.source.clone())
    }
}

#[tauri::command]
pub fn media_get(hub: tauri::State<MediaHub>) -> MediaState {
    hub.state.lock().unwrap().clone()
}

#[tauri::command]
pub fn media_control(hub: tauri::State<MediaHub>, action: String) -> Result<(), String> {
    let known = matches!(action.as_str(), "toggle" | "next" | "prev" | "shuffle" | "repeat")
        || action.strip_prefix("seek:").is_some_and(|ms| ms.parse::<u32>().is_ok());
    if !known {
        return Err(format!("unknown media action: {action}"));
    }
    hub.tx
        .lock()
        .unwrap()
        .send(Msg::Control(action))
        .map_err(|e| e.to_string())
}
