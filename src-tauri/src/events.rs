//! Events the backend emits to the frontend.

use serde::Serialize;

/// Repo rows changed in SQLite; the frontend re-reads its list. No payload.
pub const REPOS_CHANGED: &str = "sync://repos-changed";
/// Issues/PRs of one repo changed in SQLite. Payload: the repo id.
pub const ISSUES_CHANGED: &str = "sync://issues-changed";
/// Sync started/finished/failed. Payload: [`SyncStatus`].
pub const SYNC_STATUS: &str = "sync://status";
/// A desktop notification pushed to the overlay window. Payload: [`DesktopNotification`].
pub const DESKTOP_NOTIFY: &str = "notify://push";
/// Focus and navigate the main window to a specific repo and tab. Payload: [`NavigateTarget`].
pub const NAVIGATE: &str = "app://navigate";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub running: bool,
    pub last_success_at: Option<i64>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopNotification {
    pub id: String,
    pub repo_id: i64,
    pub repo_full_name: String,
    pub repo_icon_sha: Option<String>,
    pub channel: String,
    pub tab: String,
    pub title: String,
    pub message: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigateTarget {
    pub repo_id: i64,
    pub tab: String,
}
