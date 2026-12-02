// Releases list of a repo: cached rows show at once, followed by an ETag-backed refresh.
import { useEffect, useState } from "react";
import * as ipc from "../../ipc/commands";
import type { Release, RepoSummary } from "../../ipc/types";
import { useReleases } from "../../stores/releases";
import { ago, compact } from "../../shared/lib/format";
import { MarkdownBody, loadRenderer } from "../../shared/markdown/MarkdownBody";
import { ChevronIcon, DownloadIcon, ExternalIcon, PackageIcon, RefreshIcon, TagIcon } from "../../shared/ui/Icons";

export function ReleasesPanel({ repo }: { repo: RepoSummary }) {
  const data = useReleases((s) => s.byRepo[repo.id]);
  const error = useReleases((s) => s.errors[repo.id]);
  const refreshing = useReleases((s) => !!s.refreshing[repo.id]);

  useEffect(() => {
    void useReleases.getState().load(repo.id);
  }, [repo.id]);

  if (!data || data.checkedAt == null) {
    if (error) return <Note>Couldn't load releases: {error}</Note>;
    return <Note>{refreshing ? "Fetching releases…" : ""}</Note>;
  }

  const latestId = data.items.find((r) => !r.draft && !r.prerelease)?.id;

  return (
    <div>
      <div className="mb-3 flex items-center gap-2 text-[11.5px] text-subtle">
        <span>
          {error ? (
            <span className="text-warn">Offline copy · {error}</span>
          ) : (
            `${data.items.length} ${data.items.length === 1 ? "release" : "releases"} · Checked ${ago(data.checkedAt)} ago`
          )}
        </span>
        <button
          title="Refresh releases"
          disabled={refreshing}
          onClick={() => void useReleases.getState().refresh(repo.id, true)}
          className="t-fast ml-auto flex h-6 w-6 items-center justify-center rounded-md text-muted hover:bg-hover hover:text-fg disabled:opacity-40"
        >
          <RefreshIcon size={12} />
        </button>
      </div>

      {data.items.length === 0 ? (
        <Note>This repository has no published releases yet.</Note>
      ) : (
        <div className="flex flex-col gap-4">
          {data.items.map((release, idx) => (
            <ReleaseCard
              key={release.id}
              repo={repo}
              release={release}
              isLatest={release.id === latestId}
              defaultAssetsOpen={idx === 0}
            />
          ))}
        </div>
      )}
    </div>
  );
}

function ReleaseCard({
  repo,
  release,
  isLatest,
  defaultAssetsOpen,
}: {
  repo: RepoSummary;
  release: Release;
  isLatest: boolean;
  defaultAssetsOpen: boolean;
}) {
  const [html, setHtml] = useState<string>("");
  const [assetsOpen, setAssetsOpen] = useState(defaultAssetsOpen);

  useEffect(() => {
    if (!release.body) {
      setHtml("");
      return;
    }
    let alive = true;
    void loadRenderer().then((r) => {
      if (!alive) return;
      setHtml(
        r.renderMarkdown(release.body ?? "", {
          owner: repo.owner,
          name: repo.name,
          dir: "",
          defaultBranch: repo.defaultBranch,
          htmlUrl: repo.htmlUrl,
        }),
      );
    });
    return () => {
      alive = false;
    };
  }, [release.body, repo.owner, repo.name, repo.defaultBranch, repo.htmlUrl]);

  const ts = release.publishedAt ?? release.createdAt;
  const title = release.name || release.tagName;

  return (
    <article className="overflow-hidden rounded-xl border border-line bg-elev">
      <div className="flex items-start gap-3 border-b border-line px-4 py-3">
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <h2 className="selectable text-[15px] font-semibold tracking-tight text-fg">{title}</h2>
            <span className="inline-flex items-center gap-1 rounded-md border border-line bg-bg px-1.5 py-0.5 font-mono text-[11px] text-muted">
              <TagIcon size={11} className="text-subtle" />
              {release.tagName}
            </span>
            {isLatest && (
              <span className="rounded-full border border-success/40 bg-success/10 px-2 py-px text-[10.5px] font-medium text-success">
                Latest
              </span>
            )}
            {release.prerelease && (
              <span className="rounded-full border border-warn/40 bg-warn/10 px-2 py-px text-[10.5px] font-medium text-warn">
                Pre-release
              </span>
            )}
            {release.draft && (
              <span className="rounded-full border border-line-strong bg-active px-2 py-px text-[10.5px] font-medium text-muted">
                Draft
              </span>
            )}
          </div>
          <div className="mt-1.5 flex items-center gap-2 text-[11.5px] text-subtle">
            {release.author && (
              <span className="flex items-center gap-1.5 text-muted">
                {release.authorAvatar && (
                  <img src={`${release.authorAvatar}&s=32`} alt="" className="h-4 w-4 rounded-full" />
                )}
                {release.author}
              </span>
            )}
            <span>·</span>
            <span title={new Date(ts * 1000).toLocaleString()}>
              {release.publishedAt ? `released ${ago(ts)} ago` : `created ${ago(ts)} ago`}
            </span>
          </div>
        </div>
        <button
          title="Open release on GitHub"
          onClick={() => void ipc.openExternal(release.htmlUrl)}
          className="t-fast flex h-7 w-7 shrink-0 items-center justify-center rounded-md border border-line text-muted hover:bg-hover hover:text-fg"
        >
          <ExternalIcon size={12} />
        </button>
      </div>

      {release.body && html && (
        <div className="px-5 py-4">
          <MarkdownBody html={html} repoId={repo.id} />
        </div>
      )}

      {release.assets.length > 0 && (
        <div className="border-t border-line bg-bg/50 px-4 py-2.5">
          <button
            onClick={() => setAssetsOpen((o) => !o)}
            className="t-fast flex w-full items-center gap-1.5 text-left text-[12px] font-medium text-muted hover:text-fg"
          >
            <ChevronIcon size={12} className={`t-fast ${assetsOpen ? "rotate-90" : ""}`} />
            <PackageIcon size={12} className="text-subtle" />
            <span>Assets</span>
            <span className="rounded-full bg-active px-1.5 text-[10.5px] text-subtle">{release.assets.length}</span>
          </button>
          {assetsOpen && (
            <div className="mt-2 flex flex-col divide-y divide-line overflow-hidden rounded-lg border border-line bg-elev">
              {release.assets.map((a) => (
                <button
                  key={a.id}
                  onClick={() => void ipc.openExternal(a.browserDownloadUrl)}
                  title="Download asset in browser"
                  className="t-fast group flex items-center gap-2.5 px-3 py-2 text-left text-[12px] hover:bg-hover"
                >
                  <DownloadIcon size={12} className="shrink-0 text-subtle group-hover:text-accent" />
                  <span className="min-w-0 flex-1 truncate font-mono text-[11.5px] text-fg">{a.name}</span>
                  <span className="shrink-0 text-[11px] text-subtle">{formatBytes(a.size)}</span>
                  {a.downloadCount > 0 && (
                    <span className="shrink-0 text-[11px] text-subtle">· {compact(a.downloadCount)} dl</span>
                  )}
                </button>
              ))}
            </div>
          )}
        </div>
      )}
    </article>
  );
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

function Note({ children }: { children: React.ReactNode }) {
  return <div className="py-8 text-center text-[12px] text-subtle">{children}</div>;
}
