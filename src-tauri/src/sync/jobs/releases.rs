//! GitHub Releases refresh (REST, ETag conditional GET).

use crate::db::releases::{self as store, Release, ReleaseAsset, ReleaseList};
use crate::db::{self, content, repos, state, Db};
use crate::error::Result;
use crate::github::model::parse_timestamp;
use crate::github::{Cached, ReadApi};

/// Reuse the cached list within this window unless the user explicitly refreshes.
const TTL: i64 = 15;

pub async fn refresh(db: &Db, gh: &ReadApi, repo_id: i64, force: bool) -> Result<ReleaseList> {
    let loc = repos::locate(&db.read(), repo_id)?;
    let key = store::state_key(repo_id);
    let last = state::sync_state(&db.read(), &key)?.last_success_at;
    if !force && last.is_some_and(|t| db::now() - t < TTL) {
        return store::get(&db.read(), repo_id);
    }

    let have = last.is_some();
    let url = ReadApi::releases_path(&loc.owner, &loc.name);
    let etag = if have { content::cache_entry(&db.read(), &url)?.and_then(|e| e.etag) } else { None };

    if let Cached::Fresh { etag, value } = gh.releases(&loc.owner, &loc.name, etag.as_deref()).await? {
        let rows: Vec<Release> = value
            .into_iter()
            .map(|r| Release {
                id: r.id,
                tag_name: r.tag_name,
                name: r.name.filter(|s| !s.trim().is_empty()),
                body: r.body.filter(|s| !s.trim().is_empty()),
                draft: r.draft,
                prerelease: r.prerelease,
                author: r.author.as_ref().map(|a| a.login.clone()),
                author_avatar: r.author.and_then(|a| a.avatar_url),
                html_url: r.html_url,
                created_at: parse_timestamp(&r.created_at).unwrap_or(0),
                published_at: r.published_at.as_deref().and_then(parse_timestamp),
                assets: r
                    .assets
                    .into_iter()
                    .map(|a| ReleaseAsset {
                        id: a.id,
                        name: a.name,
                        size: a.size,
                        download_count: a.download_count,
                        browser_download_url: a.browser_download_url,
                        content_type: a.content_type,
                    })
                    .collect(),
            })
            .collect();
        let mut w = db.write();
        store::set(&mut w, repo_id, &rows)?;
        content::set_cache_entry(&w, &url, etag.as_deref(), None, db::now())?;
    }

    state::sync_success(&db.write(), &key, db::now())?;
    store::get(&db.read(), repo_id)
}
