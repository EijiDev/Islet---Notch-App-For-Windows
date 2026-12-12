// Toast notifications from other apps, via UserNotificationListener.
//
// Access is gated by Windows ("Notification access" privacy setting plus a
// one-time consent prompt from RequestAccessAsync). Nothing is requested
// at startup; the island asks only when the user enables the activity.
//
// Delivery: NotificationChanged is the cheap path, but for unpackaged
// (non-MSIX) apps registering it commonly fails with "Element not found".
// When it does we fall back to diffing GetNotificationsAsync every 2 s —
// a single cross-process call that's well within the idle budget.
// Contents never leave the machine; they're only emitted to our own
// island window.

use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use windows::Foundation::{Size, TypedEventHandler};
use windows::UI::Notifications::Management::{
    UserNotificationListener, UserNotificationListenerAccessStatus as Access,
};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};

static WATCHING: AtomicBool = AtomicBool::new(false);
const POLL: Duration = Duration::from_secs(2);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct NewNotification {
    id: u32,
    app: String,
    title: String,
    body: String,
    icon: Option<String>,
    ts: i64,
}

fn status_name(s: Access) -> &'static str {
    match s {
        Access::Allowed => "allowed",
        Access::Denied => "denied",
        _ => "unspecified",
    }
}

fn describe(n: &UserNotification, icons: &mut HashMap<String, Option<String>>) -> windows::core::Result<NewNotification> {
    let info = n.AppInfo()?;
    let display = info.DisplayInfo()?;
    let app = display.DisplayName()?.to_string();
    let app_id = info.AppUserModelId().map(|s| s.to_string()).unwrap_or_else(|_| app.clone());

    let binding = n
        .Notification()?
        .Visual()?
        .GetBinding(&KnownNotificationBindings::ToastGeneric()?)?;
    let texts: Vec<String> = binding
        .GetTextElements()?
        .into_iter()
        .filter_map(|t| t.Text().ok().map(|s| s.to_string()))
        .filter(|s| !s.trim().is_empty())
        .collect();

    let icon = icons
        .entry(app_id)
        .or_insert_with(|| {
            display
                .GetLogo(Size { Width: 64.0, Height: 64.0 })
                .ok()
                .and_then(|r| crate::winrt_util::image_ref_to_data_url(&r, 64))
        })
        .clone();

    Ok(NewNotification {
        id: n.Id()?,
        app,
        title: texts.first().cloned().unwrap_or_default(),
        body: texts.iter().skip(1).cloned().collect::<Vec<_>>().join("\n"),
        icon,
        ts: chrono::Local::now().timestamp_millis(),
    })
}

fn watch(app: AppHandle) {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::Builder::new()
        .name("notification-listener".into())
        .spawn(move || {
            let Ok(listener) = UserNotificationListener::Current() else {
                WATCHING.store(false, Ordering::SeqCst);
                return;
            };
            let (tx, rx) = channel::<()>();
            let evented = listener
                .NotificationChanged(&TypedEventHandler::new(move |_, _| {
                    let _ = tx.send(());
                    Ok(())
                }))
                .is_ok();

            let mut seen: HashSet<u32> = HashSet::new();
            let mut icons: HashMap<String, Option<String>> = HashMap::new();
            let mut first = true;

            loop {
                if let Ok(list) = listener
                    .GetNotificationsAsync(NotificationKinds::Toast)
                    .and_then(|op| op.get())
                {
                    let mut current = HashSet::new();
                    for n in list {
                        let Ok(id) = n.Id() else { continue };
                        current.insert(id);
                        // The first pass only records what's already in
                        // Action Center; those aren't "new".
                        if !first && !seen.contains(&id) {
                            if let Ok(payload) = describe(&n, &mut icons) {
                                let _ = app.emit("notification:new", payload);
                            }
                        }
                    }
                    seen = current;
                    first = false;
                }

                let wait = if evented { Duration::from_secs(60) } else { POLL };
                match rx.recv_timeout(wait) {
                    Ok(()) | Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) if evented => break,
                    Err(RecvTimeoutError::Disconnected) => std::thread::sleep(POLL),
                }
            }
            WATCHING.store(false, Ordering::SeqCst);
        })
        .expect("spawn notification listener");
}

/// Starts watching if access was granted on a previous run.
pub fn start(app: &AppHandle) {
    let granted = UserNotificationListener::Current()
        .and_then(|l| l.GetAccessStatus())
        .map(|s| s == Access::Allowed)
        .unwrap_or(false);
    if granted {
        watch(app.clone());
    }
}

#[tauri::command]
pub fn notifications_status() -> String {
    UserNotificationListener::Current()
        .and_then(|l| l.GetAccessStatus())
        .map(status_name)
        .unwrap_or("unavailable")
        .into()
}

/// Shows the Windows consent prompt (first time only) and starts watching
/// if granted. Async so the blocking `.get()` runs off the UI thread.
#[tauri::command]
pub async fn notifications_request(app: AppHandle) -> String {
    let result = tauri::async_runtime::spawn_blocking(|| {
        UserNotificationListener::Current()
            .and_then(|l| l.RequestAccessAsync())
            .and_then(|op| op.get())
    })
    .await;
    match result {
        Ok(Ok(status)) => {
            if status == Access::Allowed {
                watch(app);
            }
            status_name(status).into()
        }
        _ => "unavailable".into(),
    }
}
