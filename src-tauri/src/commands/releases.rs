//! Releases IPC: cached read and ETag-backed refresh.

use tauri::State;

use crate::db::releases::{self, ReleaseList};
use crate::sync::jobs;
use crate::AppState;

#[tauri::command]
pub fn releases_get(state: State<'_, AppState>, repo_id: i64) -> Result<ReleaseList, String> {
    releases::get(&state.db.read(), repo_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn releases_refresh(
    state: State<'_, AppState>,
    repo_id: i64,
    force: Option<bool>,
) -> Result<ReleaseList, String> {
    jobs::releases::refresh(&state.db, &state.gh, repo_id, force.unwrap_or(false))
        .await
        .map_err(|e| e.to_string())
}
