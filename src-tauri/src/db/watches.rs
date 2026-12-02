//! Per-repo notification watch subscriptions.

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::error::Result;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoWatch {
    pub repo_id: i64,
    pub channel: String,
    pub last_seen: Option<String>,
    pub updated_at: i64,
}

pub fn list_for_repo(conn: &Connection, repo_id: i64) -> Result<Vec<RepoWatch>> {
    let mut stmt = conn.prepare_cached(
        "SELECT repo_id, channel, last_seen, updated_at
         FROM repo_watches WHERE repo_id = ?1 ORDER BY channel",
    )?;
    let rows = stmt
        .query_map([repo_id], |r| {
            Ok(RepoWatch {
                repo_id: r.get(0)?,
                channel: r.get(1)?,
                last_seen: r.get(2)?,
                updated_at: r.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

pub fn list_all(conn: &Connection) -> Result<Vec<RepoWatch>> {
    let mut stmt = conn.prepare_cached(
        "SELECT w.repo_id, w.channel, w.last_seen, w.updated_at
         FROM repo_watches w
         JOIN repos r ON r.id = w.repo_id
         WHERE r.gone = 0
         ORDER BY w.repo_id, w.channel",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok(RepoWatch {
                repo_id: r.get(0)?,
                channel: r.get(1)?,
                last_seen: r.get(2)?,
                updated_at: r.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

pub fn upsert(conn: &Connection, repo_id: i64, channel: &str, last_seen: Option<&str>, now: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO repo_watches (repo_id, channel, last_seen, updated_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(repo_id, channel) DO UPDATE SET last_seen = excluded.last_seen, updated_at = excluded.updated_at",
        params![repo_id, channel, last_seen, now],
    )?;
    Ok(())
}

pub fn remove(conn: &Connection, repo_id: i64, channel: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM repo_watches WHERE repo_id = ?1 AND channel = ?2",
        params![repo_id, channel],
    )?;
    Ok(())
}

pub fn update_last_seen(conn: &Connection, repo_id: i64, channel: &str, last_seen: &str, now: i64) -> Result<()> {
    conn.execute(
        "UPDATE repo_watches SET last_seen = ?3, updated_at = ?4 WHERE repo_id = ?1 AND channel = ?2",
        params![repo_id, channel, last_seen, now],
    )?;
    Ok(())
}
