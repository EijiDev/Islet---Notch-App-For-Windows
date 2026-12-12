// Screen time: which app is in front, as sessions in a local SQLite DB.
//
// Event-driven: a WinEvent hook (EVENT_SYSTEM_FOREGROUND) reports every
// app switch the moment it happens, so session boundaries are exact.
// The same thread owns a hidden top-level window that receives:
//   - WM_WTSSESSION_CHANGE  lock / unlock      -> pause / resume
//   - WM_POWERBROADCAST     sleep / resume and display on/off
//   - WM_TIMER (5 s)        idle check (no event fires when you walk away),
//                           day rollover, and the once-a-minute flush.
//
// Counting rules:
//   - only while unlocked, awake, with the display on;
//   - after 2 min without input, stop counting — unless the foreground
//     app is the one playing media (watching a video counts);
//   - never our own windows, the desktop/taskbar or shell UI (apps.rs).
//
// Today's totals live in memory (with the open session added live), so
// IPC reads never touch SQLite; closed sessions are written in a batch
// once a minute and on exit. 30 days are kept. Nothing leaves the machine.

use crate::apps::{self, AppIdentity};
use chrono::{Duration as ChronoDuration, Local, NaiveDate, TimeZone};
use rusqlite::{params, Connection};
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Manager};
use windows::core::w;
use windows::core::GUID;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING};
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetForegroundWindow, GetMessageW,
    RegisterClassW, SetTimer, TranslateMessage, DEVICE_NOTIFY_WINDOW_HANDLE, EVENT_SYSTEM_FOREGROUND,
    MSG, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE,
    WINDOW_EX_STYLE, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_POWERBROADCAST, WM_TIMER,
    WM_WTSSESSION_CHANGE, WNDCLASSW, WS_OVERLAPPED,
};

const TICK_MS: u32 = 5_000;
const IDLE_SECS: i64 = 120;
const FLUSH_EVERY_TICKS: u32 = 12; // once a minute
const KEEP_DAYS: i64 = 30;
/// A gap between ticks longer than this means the machine was asleep.
const SLEEP_GAP_SECS: i64 = 30;

const GUID_CONSOLE_DISPLAY_STATE: GUID = GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47);
const WTS_SESSION_LOCK: usize = 7;
const WTS_SESSION_UNLOCK: usize = 8;

struct AppRow {
    key: String,
    name: String,
    exe: Option<String>,
    aumid: Option<String>,
}

struct Open {
    app: i64,
    start: i64,
}

struct PastCache {
    /// Built for this "today"; rebuilt after midnight.
    today: NaiveDate,
    /// The 6 days before today, oldest first.
    days: Vec<(NaiveDate, i64)>,
    apps: HashMap<i64, i64>,
}

pub struct Tracker {
    db: Connection,
    apps: HashMap<i64, AppRow>,
    by_key: HashMap<String, i64>,
    today: NaiveDate,
    /// Closed sessions of today (flushed or not), seconds per app.
    today_totals: HashMap<i64, i64>,
    /// Closed sessions not yet written: (app, start, end, day).
    pending: Vec<(i64, i64, i64, String)>,
    open: Option<Open>,
    /// App in the foreground (resolved), counted or not.
    fg: Option<i64>,
    fg_hwnd: isize,
    locked: bool,
    suspended: bool,
    display_off: bool,
    idle: bool,
    last_tick: i64,
    ticks: u32,
    past: Option<PastCache>,
}

pub struct UsageState(pub Mutex<Tracker>);

static APP: OnceLock<AppHandle> = OnceLock::new();

fn now_ts() -> i64 {
    Local::now().timestamp()
}

fn day_of(ts: i64) -> NaiveDate {
    Local.timestamp_opt(ts, 0).single().map(|d| d.date_naive()).unwrap_or_else(|| Local::now().date_naive())
}

fn day_str(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

fn midnight_ts(d: NaiveDate) -> i64 {
    Local
        .from_local_datetime(&d.and_hms_opt(0, 0, 0).unwrap())
        .earliest()
        .map(|t| t.timestamp())
        .unwrap_or_else(now_ts)
}

fn idle_seconds() -> i64 {
    unsafe {
        let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if !GetLastInputInfo(&mut info).as_bool() {
            return 0;
        }
        (GetTickCount().wrapping_sub(info.dwTime) / 1000) as i64
    }
}

impl Tracker {
    fn open_db(app: &AppHandle) -> rusqlite::Result<Connection> {
        let path = crate::store::data_dir(app).join("screentime.db");
        let db = Connection::open(path)?;
        db.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS apps (
               id    INTEGER PRIMARY KEY,
               key   TEXT NOT NULL UNIQUE,
               name  TEXT NOT NULL,
               exe   TEXT,
               aumid TEXT
             );
             CREATE TABLE IF NOT EXISTS sessions (
               id     INTEGER PRIMARY KEY,
               app_id INTEGER NOT NULL REFERENCES apps(id),
               start  INTEGER NOT NULL,
               end    INTEGER NOT NULL,
               day    TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS sessions_day ON sessions(day);
             CREATE VIEW IF NOT EXISTS daily_usage AS
               SELECT day, app_id, SUM(end - start) AS seconds FROM sessions GROUP BY day, app_id;",
        )?;
        Ok(db)
    }

    fn new(app: &AppHandle) -> rusqlite::Result<Self> {
        let db = Self::open_db(app)?;
        let today = Local::now().date_naive();
        let mut t = Tracker {
            db,
            apps: HashMap::new(),
            by_key: HashMap::new(),
            today,
            today_totals: HashMap::new(),
            pending: Vec::new(),
            open: None,
            fg: None,
            fg_hwnd: 0,
            locked: false,
            suspended: false,
            display_off: false,
            idle: false,
            last_tick: now_ts(),
            ticks: 0,
            past: None,
        };
        t.import_legacy(app);
        t.prune();
        t.load_apps()?;
        t.load_today()?;
        Ok(t)
    }

    fn load_apps(&mut self) -> rusqlite::Result<()> {
        let mut stmt = self.db.prepare("SELECT id, key, name, exe, aumid FROM apps")?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, AppRow { key: r.get(1)?, name: r.get(2)?, exe: r.get(3)?, aumid: r.get(4)? }))
        })?;
        for row in rows.flatten() {
            self.by_key.insert(row.1.key.clone(), row.0);
            self.apps.insert(row.0, row.1);
        }
        Ok(())
    }

    fn load_today(&mut self) -> rusqlite::Result<()> {
        self.today_totals = self.query_apps(&day_str(self.today), &day_str(self.today))?;
        Ok(())
    }

    /// Per-app seconds for days in [from, to] (inclusive, YYYY-MM-DD).
    fn query_apps(&self, from: &str, to: &str) -> rusqlite::Result<HashMap<i64, i64>> {
        let mut stmt = self
            .db
            .prepare_cached("SELECT app_id, SUM(seconds) FROM daily_usage WHERE day >= ?1 AND day <= ?2 GROUP BY app_id")?;
        let rows = stmt.query_map(params![from, to], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
        Ok(rows.flatten().collect())
    }

    fn prune(&self) {
        let cutoff = day_str(self.today - ChronoDuration::days(KEEP_DAYS - 1));
        let _ = self.db.execute("DELETE FROM sessions WHERE day < ?1", params![cutoff]);
    }

    /// The previous tracker kept one JSON file of {app name: seconds} per
    /// day. Bring the last 30 days over once, as one session per app/day,
    /// so the week view doesn't start empty.
    fn import_legacy(&mut self, app: &AppHandle) {
        let dir = crate::store::data_dir(app).join("usage");
        let Ok(entries) = fs::read_dir(&dir) else { return };
        let cutoff = self.today - ChronoDuration::days(KEEP_DAYS - 1);
        let Ok(tx) = self.db.unchecked_transaction() else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(date) = path
                .file_stem()
                .and_then(|s| NaiveDate::parse_from_str(&s.to_string_lossy(), "%Y-%m-%d").ok())
            else {
                continue;
            };
            if date < cutoff {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&path) else { continue };
            let Ok(map) = serde_json::from_str::<HashMap<String, i64>>(&raw) else { continue };
            let noon = midnight_ts(date) + 12 * 3600;
            for (name, secs) in map {
                let key = format!("legacy:{name}");
                let id: rusqlite::Result<i64> = tx.query_row(
                    "INSERT INTO apps(key, name) VALUES (?1, ?2)
                     ON CONFLICT(key) DO UPDATE SET name = excluded.name RETURNING id",
                    params![key, name],
                    |r| r.get(0),
                );
                if let Ok(id) = id {
                    let _ = tx.execute(
                        "INSERT INTO sessions(app_id, start, end, day) VALUES (?1, ?2, ?3, ?4)",
                        params![id, noon, noon + secs, day_str(date)],
                    );
                }
            }
        }
        if tx.commit().is_ok() {
            let _ = fs::rename(&dir, dir.with_file_name("usage-imported"));
        }
    }

    fn app_id(&mut self, ident: &AppIdentity) -> Option<i64> {
        if let Some(id) = self.by_key.get(&ident.key) {
            return Some(*id);
        }
        let id: i64 = self
            .db
            .query_row(
                "INSERT INTO apps(key, name, exe, aumid) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(key) DO UPDATE SET name = excluded.name, exe = excluded.exe, aumid = excluded.aumid
                 RETURNING id",
                params![ident.key, ident.name, ident.exe, ident.aumid],
                |r| r.get(0),
            )
            .ok()?;
        self.by_key.insert(ident.key.clone(), id);
        self.apps.insert(
            id,
            AppRow { key: ident.key.clone(), name: ident.name.clone(), exe: ident.exe.clone(), aumid: ident.aumid.clone() },
        );
        Some(id)
    }

    fn active(&self) -> bool {
        !self.locked && !self.suspended && !self.display_off && !self.idle
    }

    fn close_open(&mut self, end: i64) {
        if let Some(open) = self.open.take() {
            let end = end.max(open.start);
            if end > open.start {
                let day = day_of(open.start);
                if day == self.today {
                    *self.today_totals.entry(open.app).or_insert(0) += end - open.start;
                }
                self.pending.push((open.app, open.start, end, day_str(day)));
            }
        }
    }

    fn reopen(&mut self, at: i64) {
        if self.open.is_none() && self.active() {
            if let Some(app) = self.fg {
                self.open = Some(Open { app, start: at });
            }
        }
    }

    fn set_foreground(&mut self, hwnd: isize, app: Option<i64>) {
        self.fg_hwnd = hwnd;
        if self.fg == app && (self.open.is_some() || !self.active()) {
            return;
        }
        let now = now_ts();
        self.close_open(now);
        self.fg = app;
        self.reopen(now);
    }

    /// Pause or resume counting after a lock/sleep/display change.
    fn set_flag(&mut self, f: impl FnOnce(&mut Self)) {
        let now = now_ts();
        let was = self.active();
        f(self);
        let is = self.active();
        if was && !is {
            self.close_open(now);
        } else if !was && is {
            self.reopen(now);
        }
    }

    fn fg_is_playing_media(&self, playing: &Option<String>) -> bool {
        let (Some(source), Some(fg)) = (playing, self.fg) else { return false };
        let Some(row) = self.apps.get(&fg) else { return false };
        let source = source.to_ascii_lowercase();
        if row.aumid.as_deref().map(|a| a.eq_ignore_ascii_case(&source)).unwrap_or(false) {
            return true;
        }
        // Desktop apps report e.g. "Chrome", "Spotify.exe", "MSEdge".
        row.exe
            .as_deref()
            .and_then(|e| std::path::Path::new(e).file_stem())
            .map(|s| {
                let stem = s.to_string_lossy().to_ascii_lowercase();
                source.contains(&stem) || stem.contains(source.trim_end_matches(".exe"))
            })
            .unwrap_or(false)
    }

    fn tick(&mut self, playing: Option<String>) {
        let now = now_ts();

        // Missed ticks: the machine slept without a PBT_APMSUSPEND we saw.
        if now - self.last_tick > SLEEP_GAP_SECS && self.open.is_some() {
            self.close_open(self.last_tick);
            self.reopen(now);
        }
        self.last_tick = now;

        // Midnight: end today's session at 00:00 and carry on in the new day.
        let date = day_of(now);
        if date != self.today {
            let midnight = midnight_ts(date);
            let was_open = self.open.is_some();
            self.close_open(midnight);
            self.flush();
            self.today = date;
            self.today_totals.clear();
            self.past = None;
            self.prune();
            if was_open {
                self.open = self.fg.map(|app| Open { app, start: midnight });
            }
        }

        // Idle: counting stops 2 min after the last input.
        let idle_for = idle_seconds();
        let idle = idle_for >= IDLE_SECS && !self.fg_is_playing_media(&playing);
        if idle && !self.idle {
            let stopped_at = now - idle_for + IDLE_SECS;
            self.idle = true;
            self.close_open(stopped_at);
        } else if !idle && self.idle {
            self.idle = false;
            self.reopen(now);
        }

        self.ticks += 1;
        if self.ticks % FLUSH_EVERY_TICKS == 0 {
            self.flush();
        }
    }

    /// Writes closed sessions; splits the open one at "now" so at most a
    /// minute is lost if the process is killed.
    fn flush(&mut self) {
        let now = now_ts();
        if let Some(open) = &self.open {
            let app = open.app;
            if now > open.start {
                self.close_open(now);
                self.open = Some(Open { app, start: now });
            }
        }
        if self.pending.is_empty() {
            return;
        }
        let Ok(tx) = self.db.unchecked_transaction() else { return };
        {
            let Ok(mut stmt) = tx.prepare_cached("INSERT INTO sessions(app_id, start, end, day) VALUES (?1, ?2, ?3, ?4)")
            else {
                return;
            };
            for (app, start, end, day) in &self.pending {
                let _ = stmt.execute(params![app, start, end, day]);
            }
        }
        if tx.commit().is_ok() {
            self.pending.clear();
        }
    }

    // --- reads --------------------------------------------------------------------

    fn today_live(&self) -> HashMap<i64, i64> {
        let mut totals = self.today_totals.clone();
        if let Some(open) = &self.open {
            *totals.entry(open.app).or_insert(0) += (now_ts() - open.start).max(0);
        }
        totals
    }

    fn past(&mut self) -> &PastCache {
        if self.past.as_ref().map(|p| p.today != self.today).unwrap_or(true) {
            let from = self.today - ChronoDuration::days(6);
            let to = self.today - ChronoDuration::days(1);
            let mut by_day: HashMap<String, i64> = HashMap::new();
            if let Ok(mut stmt) = self
                .db
                .prepare_cached("SELECT day, SUM(seconds) FROM daily_usage WHERE day >= ?1 AND day <= ?2 GROUP BY day")
            {
                if let Ok(rows) = stmt.query_map(params![day_str(from), day_str(to)], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
                }) {
                    by_day.extend(rows.flatten());
                }
            }
            let days = (1..=6)
                .rev()
                .map(|back| {
                    let d = self.today - ChronoDuration::days(back);
                    (d, by_day.get(&day_str(d)).copied().unwrap_or(0))
                })
                .collect();
            let apps = self.query_apps(&day_str(from), &day_str(to)).unwrap_or_default();
            self.past = Some(PastCache { today: self.today, days, apps });
        }
        self.past.as_ref().unwrap()
    }
}

// --- the tracker thread -------------------------------------------------------------

fn with_tracker(f: impl FnOnce(&mut Tracker)) {
    if let Some(app) = APP.get() {
        if let Some(state) = app.try_state::<UsageState>() {
            f(&mut state.0.lock().unwrap());
        }
    }
}

fn on_foreground_window(hwnd: HWND) {
    // Resolve outside the lock: it reads version info / asks the shell.
    let ident = apps::resolve_window(hwnd);
    with_tracker(|t| {
        let id = ident.as_ref().and_then(|i| t.app_id(i));
        t.set_foreground(hwnd.0 as isize, id);
    });
}

unsafe extern "system" fn win_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if id_object == 0 {
        // OBJID_WINDOW
        on_foreground_window(hwnd);
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            let playing = APP.get().and_then(|a| a.try_state::<crate::media::MediaHub>()).and_then(|m| m.playing_source());
            // Safety net for switches with no event (e.g. a UWP app whose
            // CoreWindow wasn't attached yet when it got focus).
            let fg = GetForegroundWindow();
            let mut stale = false;
            with_tracker(|t| {
                stale = t.fg_hwnd != fg.0 as isize || (t.fg.is_none() && !fg.0.is_null());
                t.tick(playing);
            });
            if stale {
                on_foreground_window(fg);
            }
            LRESULT(0)
        }
        WM_WTSSESSION_CHANGE => {
            match wparam.0 {
                WTS_SESSION_LOCK => with_tracker(|t| t.set_flag(|t| t.locked = true)),
                WTS_SESSION_UNLOCK => with_tracker(|t| t.set_flag(|t| t.locked = false)),
                _ => {}
            }
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            match wparam.0 as u32 {
                PBT_APMSUSPEND => with_tracker(|t| {
                    t.set_flag(|t| t.suspended = true);
                    t.flush();
                }),
                PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => with_tracker(|t| {
                    t.last_tick = now_ts();
                    t.set_flag(|t| t.suspended = false);
                }),
                PBT_POWERSETTINGCHANGE if lparam.0 != 0 => {
                    let s = &*(lparam.0 as *const POWERBROADCAST_SETTING);
                    if s.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && s.DataLength >= 4 {
                        // 0 = off, 1 = on, 2 = dimmed (still on).
                        let state = std::ptr::read_unaligned(s.Data.as_ptr() as *const u32);
                        with_tracker(|t| t.set_flag(|t| t.display_off = state == 0));
                    }
                }
                _ => {}
            }
            LRESULT(1)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn start(app: &AppHandle) {
    let _ = APP.set(app.clone());
    match Tracker::new(app) {
        Ok(t) => {
            app.manage(UsageState(Mutex::new(t)));
        }
        Err(e) => {
            eprintln!("[usage] database unavailable, screen time disabled: {e}");
            return;
        }
    }
    apps::start_icon_worker(app);

    std::thread::Builder::new()
        .name("usage-tracker".into())
        .spawn(|| unsafe {
            // COM for the shell display-name lookup of packaged apps.
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let Ok(instance) = GetModuleHandleW(None) else { return };
            let class = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                hInstance: instance.into(),
                lpszClassName: w!("IslandScreenTimeTracker"),
                ..Default::default()
            };
            RegisterClassW(&class);
            // Hidden top-level (not message-only): power broadcasts are only
            // delivered to top-level windows.
            let Ok(hwnd) = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("IslandScreenTimeTracker"),
                w!(""),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None,
                None,
                instance,
                None,
            ) else {
                eprintln!("[usage] could not create tracker window");
                return;
            };
            let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
            let _ = RegisterPowerSettingNotification(
                HANDLE(hwnd.0),
                &GUID_CONSOLE_DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            );
            let _hook = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(win_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
            SetTimer(hwnd, 1, TICK_MS, None);
            on_foreground_window(GetForegroundWindow());

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        })
        .expect("spawn usage tracker");
}

/// Writes everything still in memory. Called on app exit.
pub fn shutdown(app: &AppHandle) {
    if let Some(state) = app.try_state::<UsageState>() {
        let mut t = state.0.lock().unwrap();
        let now = now_ts();
        t.close_open(now);
        t.flush();
    }
}

// --- commands ------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUsage {
    key: String,
    name: String,
    seconds: i64,
    /// Absolute path of the cached PNG (asset protocol), if extracted yet.
    icon: Option<String>,
}

#[derive(Serialize)]
pub struct DayTotal {
    date: String,
    seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppsReport {
    apps: Vec<AppUsage>,
    total: i64,
    /// Key of the app being counted right now.
    now: Option<String>,
}

fn report(app: &AppHandle, t: &Tracker, totals: HashMap<i64, i64>) -> AppsReport {
    let mut apps: Vec<AppUsage> = totals
        .into_iter()
        .filter(|(_, s)| *s > 0)
        .filter_map(|(id, seconds)| {
            let row = t.apps.get(&id)?;
            Some(AppUsage {
                key: row.key.clone(),
                name: row.name.clone(),
                seconds,
                icon: apps::icon_for(app, row.exe.as_deref(), row.aumid.as_deref()),
            })
        })
        .collect();
    apps.sort_by(|a, b| b.seconds.cmp(&a.seconds).then_with(|| a.name.cmp(&b.name)));
    let total = apps.iter().map(|a| a.seconds).sum();
    let now = t.open.as_ref().and_then(|o| t.apps.get(&o.app)).map(|r| r.key.clone());
    AppsReport { apps, total, now }
}

/// Per-app usage. `scope`: "today", "week" (last 7 days incl. today) or a
/// date "YYYY-MM-DD" within the kept range.
#[tauri::command]
pub fn usage_apps(app: AppHandle, state: tauri::State<UsageState>, scope: String) -> Result<AppsReport, String> {
    let mut t = state.0.lock().unwrap();
    let today = day_str(t.today);
    let totals = if scope == "today" || scope == today {
        t.today_live()
    } else if scope == "week" {
        let mut totals = t.past().apps.clone();
        for (id, s) in t.today_live() {
            *totals.entry(id).or_insert(0) += s;
        }
        totals
    } else {
        NaiveDate::parse_from_str(&scope, "%Y-%m-%d").map_err(|_| format!("bad scope {scope}"))?;
        t.query_apps(&scope, &scope).map_err(|e| e.to_string())?
    };
    Ok(report(&app, &t, totals))
}

/// Totals for the last 7 days, oldest first, today included (live).
#[tauri::command]
pub fn usage_week(state: tauri::State<UsageState>) -> Vec<DayTotal> {
    let mut t = state.0.lock().unwrap();
    let today_total: i64 = t.today_live().values().sum();
    let today = t.today;
    let mut out: Vec<DayTotal> =
        t.past().days.iter().map(|(d, s)| DayTotal { date: day_str(*d), seconds: *s }).collect();
    out.push(DayTotal { date: day_str(today), seconds: today_total });
    out
}
