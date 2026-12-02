// Notification bell button next to Pin in RepoView: opens a submenu to watch
// Releases, README, Code, Issues, Pull requests, and Actions for desktop notifications.
import { useEffect, useRef, useState, type ReactNode } from "react";
import * as ipc from "../../ipc/commands";
import type { RepoSummary, WatchChannel } from "../../ipc/types";
import { useWatches } from "../../stores/watches";
import { useUi } from "../../stores/ui";
import {
  BellIcon,
  BookIcon,
  CheckIcon,
  CodeIcon,
  IssueIcon,
  PrIcon,
  TagIcon,
  VolumeIcon,
  WorkflowIcon,
} from "../../shared/ui/Icons";

const CHANNELS: { id: WatchChannel; label: string; desc: string; icon: ReactNode }[] = [
  { id: "releases", label: "Releases", desc: "New releases published", icon: <TagIcon size={13} /> },
  { id: "readme", label: "README", desc: "README file updated", icon: <BookIcon size={13} /> },
  { id: "code", label: "Code", desc: "New commits pushed", icon: <CodeIcon size={13} /> },
  { id: "issues", label: "Issues", desc: "New or updated issues", icon: <IssueIcon size={13} /> },
  { id: "prs", label: "Pull requests", desc: "New or updated PRs", icon: <PrIcon size={13} /> },
  { id: "actions", label: "Actions", desc: "New workflow runs", icon: <WorkflowIcon size={13} /> },
];

const MUTE_KEY = "scrinium.notifyMuted";
const EMPTY: WatchChannel[] = [];

export function WatchMenu({ repo }: { repo: RepoSummary }) {
  const [open, setOpen] = useState(false);
  const [muted, setMuted] = useState(() => localStorage.getItem(MUTE_KEY) === "1");
  const ref = useRef<HTMLDivElement>(null);

  const active = useWatches((s) => s.byRepo[repo.id]) ?? EMPTY;
  const busy = useWatches((s) => s.busy);
  const loadRepo = useWatches((s) => s.loadRepo);
  const toggle = useWatches((s) => s.toggle);

  useEffect(() => {
    void loadRepo(repo.id);
  }, [repo.id, loadRepo]);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        setOpen(false);
      }
    };
    window.addEventListener("mousedown", onDown);
    window.addEventListener("keydown", onKey, true);
    return () => {
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("keydown", onKey, true);
    };
  }, [open]);

  const toggleMute = () => {
    const next = !muted;
    setMuted(next);
    localStorage.setItem(MUTE_KEY, next ? "1" : "0");
  };

  const onToggle = async (ch: WatchChannel) => {
    try {
      await toggle(repo.id, ch);
    } catch (e) {
      useUi.getState().notify(`Watch failed: ${e}`, "error");
    }
  };

  const count = active.length;
  const watching = count > 0;

  return (
    <div ref={ref} className="relative">
      <button
        title={watching ? `Notifications active (${count})` : "Watch for desktop notifications"}
        onClick={() => setOpen((o) => !o)}
        className={`t-fast relative flex h-7 items-center gap-1.5 rounded-md border px-2 text-[12px] ${
          watching || open
            ? "border-accent/50 bg-accent-soft text-accent"
            : "border-line text-muted hover:bg-hover hover:text-fg"
        }`}
      >
        <BellIcon size={13} filled={watching} />
        {watching && <span className="text-[11px] font-medium tabular-nums">{count}</span>}
      </button>

      {open && (
        <div
          className="absolute right-0 top-9 z-30 w-[264px] rounded-xl border border-line bg-elev p-1.5"
          style={{ boxShadow: "var(--shadow)" }}
        >
          <div className="flex items-center justify-between px-2 py-1.5">
            <span className="text-[11px] font-medium uppercase tracking-wide text-subtle">
              Desktop notifications
            </span>
            <button
              title={muted ? "Unmute notification sound" : "Mute notification sound"}
              onClick={toggleMute}
              className="t-fast flex h-6 w-6 items-center justify-center rounded-md text-muted hover:bg-hover hover:text-fg"
            >
              <VolumeIcon size={12} muted={muted} />
            </button>
          </div>

          <div className="flex flex-col gap-0.5">
            {CHANNELS.map((ch) => {
              const on = active.includes(ch.id);
              const isBusy = !!busy[`${repo.id}:${ch.id}`];
              return (
                <button
                  key={ch.id}
                  disabled={isBusy}
                  onClick={() => void onToggle(ch.id)}
                  className={`t-fast flex w-full items-center gap-2.5 rounded-lg px-2 py-1.5 text-left disabled:opacity-50 ${
                    on ? "bg-accent-soft/70 text-fg" : "text-muted hover:bg-hover hover:text-fg"
                  }`}
                >
                  <span className={on ? "text-accent" : "text-subtle"}>{ch.icon}</span>
                  <span className="min-w-0 flex-1">
                    <span className="block text-[12.5px] font-medium leading-tight text-fg">{ch.label}</span>
                    <span className="block text-[11px] text-subtle">{ch.desc}</span>
                  </span>
                  <span
                    className={`t-fast flex h-4 w-4 shrink-0 items-center justify-center rounded border ${
                      on ? "border-accent bg-accent text-white" : "border-line-strong bg-bg"
                    }`}
                  >
                    {on && <CheckIcon size={10} />}
                  </span>
                </button>
              );
            })}
          </div>

          <div className="my-1.5 h-px bg-line" />
          <button
            onClick={() => {
              const target = active[0] ?? "releases";
              void ipc.notificationTest(repo.id, target);
              setOpen(false);
            }}
            className="t-fast flex h-7 w-full items-center justify-center gap-1.5 rounded-lg text-[11.5px] text-muted hover:bg-hover hover:text-fg"
          >
            <BellIcon size={11} />
            Preview desktop notification
          </button>
        </div>
      )}
    </div>
  );
}
