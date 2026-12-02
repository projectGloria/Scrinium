//! Desktop notification overlay window management.
//!
//! Creates a borderless, transparent, always-on-top toast window positioned at the bottom-right
//! of the primary monitor so watched-repo notifications appear even when Scrinium is minimized
//! or behind other windows.

use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

use crate::events::{DesktopNotification, NavigateTarget, DESKTOP_NOTIFY, NAVIGATE};
use crate::AppState;

const NOTIF_LABEL: &str = "notification";
const NOTIF_W: f64 = 400.0;
const NOTIF_H: f64 = 360.0;
const MARGIN: i32 = 16;

static SEQ: AtomicU64 = AtomicU64::new(1);

pub fn next_id() -> String {
    format!("n-{}-{}", crate::db::now(), SEQ.fetch_add(1, Ordering::Relaxed))
}

/// Pushes a notification to the desktop overlay window (creating and positioning it if needed).
pub fn push(app: &AppHandle, notif: DesktopNotification) {
    if let Some(state) = app.try_state::<AppState>() {
        let mut q = state.pending_notifications.lock().unwrap_or_else(|e| e.into_inner());
        q.push(notif.clone());
        if q.len() > 8 {
            let drain = q.len() - 8;
            q.drain(..drain);
        }
    }

    let win = match app.get_webview_window(NOTIF_LABEL) {
        Some(w) => w,
        None => match create_window(app) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("[notify] failed to create overlay window: {e}");
                return;
            }
        },
    };

    position_bottom_right(app, &win);
    let _ = win.show();
    let _ = app.emit_to(NOTIF_LABEL, DESKTOP_NOTIFY, &notif);
}

/// Brings the main window to the foreground and navigates to the target repo + tab.
pub fn open_target(app: &AppHandle, repo_id: i64, tab: String) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        let _ = main.set_focus();
    }
    let _ = app.emit_to("main", NAVIGATE, NavigateTarget { repo_id, tab });
}

/// Hides the overlay window when all cards have been dismissed.
pub fn hide(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(NOTIF_LABEL) {
        let _ = win.hide();
    }
}

/// Closes the overlay window when the main window is closing.
pub fn close(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(NOTIF_LABEL) {
        let _ = win.close();
    }
}

fn create_window(app: &AppHandle) -> tauri::Result<tauri::WebviewWindow> {
    WebviewWindowBuilder::new(app, NOTIF_LABEL, WebviewUrl::App("index.html?window=notification".into()))
        .title("Scrinium Notification")
        .inner_size(NOTIF_W, NOTIF_H)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .focused(false)
        .visible(false)
        .build()
}

fn position_bottom_right(app: &AppHandle, win: &tauri::WebviewWindow) {
    let monitor = win
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(m) = monitor else { return };
    let scale = m.scale_factor();
    let area = m.work_area();
    let w_px = (NOTIF_W * scale).round() as i32;
    let h_px = (NOTIF_H * scale).round() as i32;
    let margin_px = (MARGIN as f64 * scale).round() as i32;
    let x = area.position.x + area.size.width as i32 - w_px - margin_px;
    let y = area.position.y + area.size.height as i32 - h_px - margin_px;
    let _ = win.set_position(PhysicalPosition::new(x.max(0), y.max(0)));
}
