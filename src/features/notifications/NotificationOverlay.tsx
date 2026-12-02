// Stylized desktop notification bar/card rendered in the always-on-top transparent overlay window.
import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import appIcon from "../../assets/icon.png";
import * as ipc from "../../ipc/commands";
import { onDesktopNotify } from "../../ipc/events";
import type { DesktopNotification, WatchChannel } from "../../ipc/types";
import { blobUrl } from "../../shared/blobUrl";
import { BookIcon, CodeIcon, IssueIcon, PrIcon, TagIcon, WorkflowIcon, XIcon } from "../../shared/ui/Icons";
import { playCalmChime } from "./chime";

const AUTO_DISMISS_MS = 8000;

const CHANNEL_META: Record<WatchChannel, { label: string; icon: ReactNode }> = {
  releases: { label: "Releases", icon: <TagIcon size={11} /> },
  readme: { label: "README", icon: <BookIcon size={11} /> },
  code: { label: "Code", icon: <CodeIcon size={11} /> },
  issues: { label: "Issues", icon: <IssueIcon size={11} /> },
  prs: { label: "Pull requests", icon: <PrIcon size={11} /> },
  actions: { label: "Actions", icon: <WorkflowIcon size={11} /> },
};

export function NotificationOverlay() {
  const [items, setItems] = useState<DesktopNotification[]>([]);
  const seen = useRef(new Set<string>());

  const pushItems = useCallback((incoming: DesktopNotification[]) => {
    const fresh = incoming.filter((n) => !seen.current.has(n.id));
    if (fresh.length === 0) return;
    fresh.forEach((n) => seen.current.add(n.id));
    setItems((prev) => [...prev, ...fresh].slice(-3));
    playCalmChime();
  }, []);

  const dismiss = useCallback((id: string) => {
    setItems((prev) => {
      const next = prev.filter((n) => n.id !== id);
      if (next.length === 0) void ipc.notificationHide();
      return next;
    });
  }, []);

  useEffect(() => {
    const unlisten = onDesktopNotify((n) => pushItems([n]));
    void ipc.notificationDrain().then((queued) => {
      if (queued.length > 0) pushItems(queued);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, [pushItems]);

  return (
    <div className="flex h-full w-full flex-col justify-end gap-2.5 bg-transparent p-2">
      {items.map((n) => (
        <NotificationCard
          key={n.id}
          item={n}
          onOpen={() => {
            void ipc.notificationOpen(n.repoId, n.tab);
            dismiss(n.id);
          }}
          onDismiss={() => dismiss(n.id)}
        />
      ))}
    </div>
  );
}

function NotificationCard({
  item,
  onOpen,
  onDismiss,
}: {
  item: DesktopNotification;
  onOpen: () => void;
  onDismiss: () => void;
}) {
  const [hovered, setHovered] = useState(false);

  useEffect(() => {
    if (hovered) return;
    const t = setTimeout(onDismiss, AUTO_DISMISS_MS);
    return () => clearTimeout(t);
  }, [hovered, onDismiss]);

  const meta = CHANNEL_META[item.channel] ?? CHANNEL_META.releases;

  return (
    <div
      role="button"
      tabIndex={0}
      onClick={onOpen}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onOpen();
        }
      }}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      className="notif-enter group relative cursor-pointer overflow-hidden rounded-xl border border-line-strong bg-elev/95 backdrop-blur-md"
      style={{ boxShadow: "0 14px 36px rgb(0 0 0 / 0.45), 0 0 0 1px rgb(124 140 255 / 0.16)" }}
    >
      {/* Subtle left accent bar */}
      <div className="absolute bottom-0 left-0 top-0 w-[3px] bg-gradient-to-b from-accent via-accent/70 to-accent/20" />

      <div className="flex items-start gap-3 py-3 pl-4 pr-3">
        <div className="relative mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-line bg-bg">
          <img
            src={item.repoIconSha ? blobUrl(item.repoIconSha) : appIcon}
            alt=""
            className="h-5 w-5 rounded-[3px] object-contain"
          />
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-1.5">
            <span className="truncate text-[11.5px] font-medium text-muted">{item.repoFullName}</span>
            <span className="inline-flex shrink-0 items-center gap-1 rounded-full bg-accent-soft px-1.5 py-px text-[10px] font-medium text-accent">
              {meta.icon}
              {meta.label}
            </span>
          </div>
          <div className="mt-0.5 truncate text-[13px] font-semibold tracking-tight text-fg">{item.title}</div>
          <div className="mt-0.5 line-clamp-2 text-[12px] leading-snug text-muted">{item.message}</div>
        </div>

        <button
          title="Dismiss"
          onClick={(e) => {
            e.stopPropagation();
            onDismiss();
          }}
          className="t-fast flex h-6 w-6 shrink-0 items-center justify-center rounded-md text-subtle hover:bg-hover hover:text-fg"
        >
          <XIcon size={11} />
        </button>
      </div>

      {/* Subtle footer hint + auto-dismiss progress bar */}
      <div className="flex items-center justify-between px-4 pb-2 text-[10.5px] text-subtle">
        <span className="flex items-center gap-1">
          <img src={appIcon} alt="" className="h-3 w-3 rounded-[2px] opacity-80" />
          Scrinium
        </span>
        <span className="t-fast text-accent opacity-80 group-hover:opacity-100">Click to open →</span>
      </div>

      <div className="h-[2px] w-full bg-line/60">
        <div
          className="notif-progress h-full bg-accent/80"
          style={{
            animationDuration: `${AUTO_DISMISS_MS}ms`,
            animationPlayState: hovered ? "paused" : "running",
          }}
        />
      </div>
    </div>
  );
}
