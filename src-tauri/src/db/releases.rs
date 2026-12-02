//! GitHub Releases cache.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseAsset {
    pub id: i64,
    pub name: String,
    pub size: i64,
    pub download_count: i64,
    pub browser_download_url: String,
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub id: i64,
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub draft: bool,
    pub prerelease: bool,
    pub author: Option<String>,
    pub author_avatar: Option<String>,
    pub html_url: String,
    pub created_at: i64,
    pub published_at: Option<i64>,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseList {
    pub items: Vec<Release>,
    /// None: never fetched for this repo.
    pub checked_at: Option<i64>,
}

pub fn state_key(repo_id: i64) -> String {
    format!("releases:{repo_id}")
}

pub fn get(conn: &Connection, repo_id: i64) -> Result<ReleaseList> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, tag_name, name, body, draft, prerelease, author, author_avatar, html_url,
                created_at, published_at, assets_json
         FROM releases
         WHERE repo_id = ?1
         ORDER BY COALESCE(published_at, created_at) DESC, id DESC",
    )?;
    let items = stmt
        .query_map([repo_id], |r| {
            let assets_json: String = r.get(11)?;
            Ok(Release {
                id: r.get(0)?,
                tag_name: r.get(1)?,
                name: r.get(2)?,
                body: r.get(3)?,
                draft: r.get(4)?,
                prerelease: r.get(5)?,
                author: r.get(6)?,
                author_avatar: r.get(7)?,
                html_url: r.get(8)?,
                created_at: r.get(9)?,
                published_at: r.get(10)?,
                assets: serde_json::from_str(&assets_json).unwrap_or_default(),
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let checked_at = super::state::sync_state(conn, &state_key(repo_id))?.last_success_at;
    Ok(ReleaseList { items, checked_at })
}

/// Replaces the repo's cached releases with the latest list from GitHub.
pub fn set(conn: &mut Connection, repo_id: i64, rows: &[Release]) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM releases WHERE repo_id = ?1", [repo_id])?;
    {
        let mut ins = tx.prepare_cached(
            "INSERT INTO releases (id, repo_id, tag_name, name, body, draft, prerelease, author,
               author_avatar, html_url, created_at, published_at, assets_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        )?;
        for r in rows {
            let assets = serde_json::to_string(&r.assets).unwrap_or_else(|_| "[]".into());
            ins.execute(params![
                r.id,
                repo_id,
                r.tag_name,
                r.name,
                r.body,
                r.draft,
                r.prerelease,
                r.author,
                r.author_avatar,
                r.html_url,
                r.created_at,
                r.published_at,
                assets,
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}
