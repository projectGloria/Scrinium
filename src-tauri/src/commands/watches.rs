//! Notification watch subscriptions and desktop notification overlay commands.

use tauri::{AppHandle, State};

use crate::db::{self, watches::{self, RepoWatch}};
use crate::events::DesktopNotification;
use crate::notify;
use crate::sync::jobs;
use crate::AppState;

#[tauri::command]
pub fn watches_list(state: State<'_, AppState>, repo_id: Option<i64>) -> Result<Vec<RepoWatch>, String> {
    let conn = state.db.read();
    match repo_id {
        Some(id) => watches::list_for_repo(&conn, id).map_err(|e| e.to_string()),
        None => watches::list_all(&conn).map_err(|e| e.to_string()),
    }
}

#[tauri::command]
pub async fn watch_toggle(
    state: State<'_, AppState>,
    repo_id: i64,
    channel: String,
    enabled: bool,
) -> Result<Vec<RepoWatch>, String> {
    if !jobs::watches::is_valid_channel(&channel) {
        return Err(format!("unknown watch channel: {channel}"));
    }
    if enabled {
        let baseline = jobs::watches::capture_baseline(&state.db, &state.gh, repo_id, &channel)
            .await
            .map_err(|e| e.to_string())?;
        watches::upsert(&state.db.write(), repo_id, &channel, baseline.as_deref(), db::now())
            .map_err(|e| e.to_string())?;
    } else {
        watches::remove(&state.db.write(), repo_id, &channel).map_err(|e| e.to_string())?;
    }
    watches::list_for_repo(&state.db.read(), repo_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn notification_test(app: AppHandle, state: State<'_, AppState>, repo_id: i64, channel: String) -> Result<(), String> {
    let ch = if jobs::watches::is_valid_channel(&channel) { channel.as_str() } else { "releases" };
    if let Some(notif) = jobs::watches::build_preview(&state.db, repo_id, ch).map_err(|e| e.to_string())? {
        notify::push(&app, notif);
    }
    Ok(())
}

#[tauri::command]
pub fn notification_open(app: AppHandle, repo_id: i64, tab: String) {
    notify::open_target(&app, repo_id, tab);
}

#[tauri::command]
pub fn notification_drain(state: State<'_, AppState>) -> Vec<DesktopNotification> {
    let mut q = state.pending_notifications.lock().unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *q)
}

#[tauri::command]
pub fn notification_hide(app: AppHandle) {
    notify::hide(&app);
}
