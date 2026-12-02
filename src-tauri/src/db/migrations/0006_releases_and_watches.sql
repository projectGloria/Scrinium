-- Releases cache and per-repo notification watches.

CREATE TABLE releases (
    id              INTEGER PRIMARY KEY,
    repo_id         INTEGER NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
    tag_name        TEXT    NOT NULL,
    name            TEXT,
    body            TEXT,
    draft           INTEGER NOT NULL DEFAULT 0,
    prerelease      INTEGER NOT NULL DEFAULT 0,
    author          TEXT,
    author_avatar   TEXT,
    html_url        TEXT    NOT NULL,
    created_at      INTEGER NOT NULL,
    published_at    INTEGER,
    assets_json     TEXT    NOT NULL DEFAULT '[]'
);

CREATE INDEX idx_releases_repo ON releases(repo_id, COALESCE(published_at, created_at) DESC, id DESC);

CREATE TABLE repo_watches (
    repo_id         INTEGER NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
    channel         TEXT    NOT NULL,
    last_seen       TEXT,
    updated_at      INTEGER NOT NULL,
    PRIMARY KEY (repo_id, channel)
);
