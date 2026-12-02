//! Background watch checker: polls watched repo channels (using ETag conditional GETs where
//! applicable) and triggers desktop notifications when genuine new updates arrive.

use tauri::AppHandle;

use crate::db::{self, watches, Db};
use crate::error::Result;
use crate::events::DesktopNotification;
use crate::github::ReadApi;
use crate::notify;

pub const CHANNELS: &[&str] = &["releases", "readme", "code", "issues", "prs", "actions"];

pub fn is_valid_channel(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

pub fn channel_to_tab(channel: &str) -> &'static str {
    match channel {
        "releases" => "releases",
        "readme" => "readme",
        "code" => "files",
        "issues" => "issues",
        "prs" => "prs",
        "actions" => "actions",
        _ => "readme",
    }
}

struct RepoMeta {
    full_name: String,
    icon_sha: Option<String>,
    default_branch: Option<String>,
    default_tree_sha: Option<String>,
    pushed_at: Option<i64>,
    issues_latest_at: Option<i64>,
    prs_latest_at: Option<i64>,
}

fn repo_meta(db: &Db, repo_id: i64) -> Result<Option<RepoMeta>> {
    let conn = db.read();
    let mut stmt = conn.prepare_cached(
        "SELECT r.full_name, i.blob_sha, r.default_branch, r.default_tree_sha, r.pushed_at,
                r.issues_latest_at, r.prs_latest_at
         FROM repos r
         LEFT JOIN repo_icons i ON i.repo_id = r.id
         WHERE r.id = ?1 AND r.gone = 0",
    )?;
    let mut rows = stmt.query([repo_id])?;
    let Some(r) = rows.next()? else { return Ok(None) };
    Ok(Some(RepoMeta {
        full_name: r.get(0)?,
        icon_sha: r.get(1)?,
        default_branch: r.get(2)?,
        default_tree_sha: r.get(3)?,
        pushed_at: r.get(4)?,
        issues_latest_at: r.get(5)?,
        prs_latest_at: r.get(6)?,
    }))
}

/// Captures the current fingerprint for a channel when the user enables a watch,
/// so existing items never fire a false notification.
pub async fn capture_baseline(db: &Db, gh: &ReadApi, repo_id: i64, channel: &str) -> Result<Option<String>> {
    let Some(meta) = repo_meta(db, repo_id)? else { return Ok(None) };
    let fp = match channel {
        "releases" => {
            let list = super::releases::refresh(db, gh, repo_id, false).await.ok()
                .or_else(|| db::releases::get(&db.read(), repo_id).ok());
            list.and_then(|l| l.items.first().map(|r| r.id.to_string())).unwrap_or_else(|| "none".into())
        }
        "readme" => {
            let r = super::readme::refresh(db, gh, repo_id).await.ok().flatten()
                .or_else(|| db::content::readme(&db.read(), repo_id).ok().flatten());
            r.and_then(|r| r.sha).unwrap_or_else(|| "none".into())
        }
        "code" => code_fingerprint(&meta),
        "issues" => meta.issues_latest_at.map(|t| t.to_string()).unwrap_or_else(|| "0".into()),
        "prs" => meta.prs_latest_at.map(|t| t.to_string()).unwrap_or_else(|| "0".into()),
        "actions" => {
            let a = super::actions::refresh(db, gh, repo_id).await.ok()
                .or_else(|| db::actions::get(&db.read(), repo_id).ok());
            a.and_then(|a| a.runs.first().map(|r| r.id.to_string())).unwrap_or_else(|| "none".into())
        }
        _ => return Ok(None),
    };
    Ok(Some(fp))
}

fn code_fingerprint(meta: &RepoMeta) -> String {
    format!(
        "{}:{}",
        meta.default_tree_sha.as_deref().unwrap_or(""),
        meta.pushed_at.unwrap_or(0)
    )
}

/// Checks all watched repo channels and emits desktop notifications for any new activity.
pub async fn run(app: &AppHandle, db: &Db, gh: &ReadApi) -> Result<()> {
    let list = watches::list_all(&db.read())?;
    if list.is_empty() {
        return Ok(());
    }
    for w in list {
        if let Err(e) = check_one(app, db, gh, &w).await {
            eprintln!("[watches] repo {} ({}) failed: {e}", w.repo_id, w.channel);
        }
    }
    Ok(())
}

async fn check_one(app: &AppHandle, db: &Db, gh: &ReadApi, w: &watches::RepoWatch) -> Result<()> {
    let Some(meta) = repo_meta(db, w.repo_id)? else { return Ok(()) };
    let prev = w.last_seen.as_deref();

    let update: Option<(String, String, String)> = match w.channel.as_str() {
        "releases" => {
            let list = super::releases::refresh(db, gh, w.repo_id, true).await?;
            let Some(latest) = list.items.first() else { return Ok(()) };
            let fp = latest.id.to_string();
            if prev.is_some() && prev != Some(fp.as_str()) {
                let label = latest.name.as_deref().unwrap_or(&latest.tag_name);
                let msg = if label == latest.tag_name {
                    format!("New release {} published", latest.tag_name)
                } else {
                    format!("New release {} — {}", latest.tag_name, label)
                };
                Some((fp, "New Release".into(), msg))
            } else {
                if prev.is_none() {
                    let _ = watches::update_last_seen(&db.write(), w.repo_id, &w.channel, &fp, db::now());
                }
                None
            }
        }
        "readme" => {
            let Some(readme) = super::readme::refresh(db, gh, w.repo_id).await? else { return Ok(()) };
            let Some(fp) = readme.sha else { return Ok(()) };
            if prev.is_some() && prev != Some(fp.as_str()) {
                let path = readme.path.as_deref().unwrap_or("README.md");
                Some((fp, "README Updated".into(), format!("{path} was updated on the default branch")))
            } else {
                if prev.is_none() {
                    let _ = watches::update_last_seen(&db.write(), w.repo_id, &w.channel, &fp, db::now());
                }
                None
            }
        }
        "code" => {
            let fp = code_fingerprint(&meta);
            if prev.is_some() && prev != Some(fp.as_str()) {
                let branch = meta.default_branch.as_deref().unwrap_or("default branch");
                Some((fp, "New Code Pushed".into(), format!("New commits pushed to {branch}")))
            } else {
                if prev.is_none() {
                    let _ = watches::update_last_seen(&db.write(), w.repo_id, &w.channel, &fp, db::now());
                }
                None
            }
        }
        "issues" => {
            let fp = meta.issues_latest_at.map(|t| t.to_string()).unwrap_or_else(|| "0".into());
            let changed = prev
                .and_then(|p| p.parse::<i64>().ok())
                .zip(meta.issues_latest_at)
                .is_some_and(|(old, new)| new > old);
            if changed {
                Some((fp, "Issue Activity".into(), "New or updated issues in this repository".into()))
            } else {
                if prev.is_none() {
                    let _ = watches::update_last_seen(&db.write(), w.repo_id, &w.channel, &fp, db::now());
                }
                None
            }
        }
        "prs" => {
            let fp = meta.prs_latest_at.map(|t| t.to_string()).unwrap_or_else(|| "0".into());
            let changed = prev
                .and_then(|p| p.parse::<i64>().ok())
                .zip(meta.prs_latest_at)
                .is_some_and(|(old, new)| new > old);
            if changed {
                Some((fp, "Pull Request Activity".into(), "New or updated pull requests".into()))
            } else {
                if prev.is_none() {
                    let _ = watches::update_last_seen(&db.write(), w.repo_id, &w.channel, &fp, db::now());
                }
                None
            }
        }
        "actions" => {
            let actions = super::actions::refresh(db, gh, w.repo_id).await?;
            let Some(latest) = actions.runs.first() else { return Ok(()) };
            let fp = latest.id.to_string();
            if prev.is_some() && prev != Some(fp.as_str()) {
                let name = latest.title.as_deref().or(latest.name.as_deref()).unwrap_or("Workflow run");
                let status = latest.conclusion.as_deref().or(latest.status.as_deref()).unwrap_or("triggered");
                Some((fp, "Workflow Run".into(), format!("{name} ({status})")))
            } else {
                if prev.is_none() {
                    let _ = watches::update_last_seen(&db.write(), w.repo_id, &w.channel, &fp, db::now());
                }
                None
            }
        }
        _ => None,
    };

    if let Some((fp, title, message)) = update {
        watches::update_last_seen(&db.write(), w.repo_id, &w.channel, &fp, db::now())?;
        notify::push(
            app,
            DesktopNotification {
                id: notify::next_id(),
                repo_id: w.repo_id,
                repo_full_name: meta.full_name,
                repo_icon_sha: meta.icon_sha,
                channel: w.channel.clone(),
                tab: channel_to_tab(&w.channel).into(),
                title,
                message,
                created_at: db::now(),
            },
        );
    }

    Ok(())
}

/// Builds a preview notification for a repo/channel so the user can test the bar & chime immediately.
pub fn build_preview(db: &Db, repo_id: i64, channel: &str) -> Result<Option<DesktopNotification>> {
    let Some(meta) = repo_meta(db, repo_id)? else { return Ok(None) };
    let (title, message) = match channel {
        "releases" => {
            let latest = db::releases::get(&db.read(), repo_id)?.items.into_iter().next();
            match latest {
                Some(r) => ("New Release".into(), format!("New release {} published", r.tag_name)),
                None => ("New Release".into(), "New release v1.0.0 published".into()),
            }
        }
        "readme" => ("README Updated".into(), "README.md was updated on the default branch".into()),
        "code" => {
            let b = meta.default_branch.as_deref().unwrap_or("main");
            ("New Code Pushed".into(), format!("New commits pushed to {b}"))
        }
        "issues" => ("Issue Activity".into(), "New or updated issues in this repository".into()),
        "prs" => ("Pull Request Activity".into(), "New or updated pull requests".into()),
        "actions" => ("Workflow Run".into(), "CI workflow completed successfully".into()),
        _ => ("Repository Update".into(), "New activity detected".into()),
    };
    Ok(Some(DesktopNotification {
        id: notify::next_id(),
        repo_id,
        repo_full_name: meta.full_name,
        repo_icon_sha: meta.icon_sha,
        channel: channel.into(),
        tab: channel_to_tab(channel).into(),
        title,
        message,
        created_at: db::now(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::repos::{self, RepoRow};

    #[test]
    fn repo_meta_and_watch_roundtrip() {
        let db = Db::open_in_memory().unwrap();
        let row = RepoRow {
            id: 42,
            node_id: "R_42".into(),
            owner: "octo".into(),
            name: "hello".into(),
            full_name: "octo/hello".into(),
            owner_is_org: false,
            description: None,
            homepage: None,
            topics: String::new(),
            primary_language: None,
            is_private: false,
            is_fork: false,
            is_archived: false,
            default_branch: Some("main".into()),
            stars: 1,
            forks: 0,
            open_issues: 0,
            open_prs: 0,
            pushed_at: Some(1000),
            updated_at: Some(1000),
            html_url: "https://github.com/octo/hello".into(),
            ssh_url: "git@github.com:octo/hello.git".into(),
            clone_url: "https://github.com/octo/hello.git".into(),
            default_tree_sha: Some("abc123".into()),
            issues_latest_at: Some(900),
            prs_latest_at: Some(950),
            languages: vec![],
        };
        repos::upsert_page(&mut db.write(), &[row], 1000).unwrap();

        let preview = build_preview(&db, 42, "releases").unwrap().unwrap();
        assert_eq!(preview.repo_full_name, "octo/hello");
        assert_eq!(preview.tab, "releases");

        watches::upsert(&db.write(), 42, "releases", Some("100"), 1000).unwrap();
        let list = watches::list_for_repo(&db.read(), 42).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].channel, "releases");

        watches::remove(&db.write(), 42, "releases").unwrap();
        assert!(watches::list_for_repo(&db.read(), 42).unwrap().is_empty());
    }
}
