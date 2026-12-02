// Typed subscriptions to backend events.
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { DesktopNotification, NavigateTarget, SyncStatus } from "./types";

export const onReposChanged = (cb: () => void): Promise<UnlistenFn> =>
  listen("sync://repos-changed", () => cb());

export const onSyncStatus = (cb: (s: SyncStatus) => void): Promise<UnlistenFn> =>
  listen<SyncStatus>("sync://status", (e) => cb(e.payload));

/** Issues/PRs of one repo changed in SQLite (background sync). */
export const onIssuesChanged = (cb: (repoId: number) => void): Promise<UnlistenFn> =>
  listen<number>("sync://issues-changed", (e) => cb(e.payload));

/** Desktop notification pushed to the overlay window. */
export const onDesktopNotify = (cb: (n: DesktopNotification) => void): Promise<UnlistenFn> =>
  listen<DesktopNotification>("notify://push", (e) => cb(e.payload));

/** Main window should focus/navigate to a repo + tab (from clicking a notification card). */
export const onNavigate = (cb: (t: NavigateTarget) => void): Promise<UnlistenFn> =>
  listen<NavigateTarget>("app://navigate", (e) => cb(e.payload));
