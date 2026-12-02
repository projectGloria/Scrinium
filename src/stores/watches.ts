import { create } from "zustand";
import * as ipc from "../ipc/commands";
import type { WatchChannel } from "../ipc/types";

interface WatchesState {
  /** Active watched channels per repo id. */
  byRepo: Record<number, WatchChannel[]>;
  busy: Record<string, boolean>;
  loadRepo: (repoId: number) => Promise<void>;
  toggle: (repoId: number, channel: WatchChannel) => Promise<void>;
}

export const useWatches = create<WatchesState>((set, get) => ({
  byRepo: {},
  busy: {},
  loadRepo: async (repoId) => {
    try {
      const list = await ipc.watchesList(repoId);
      set((s) => ({ byRepo: { ...s.byRepo, [repoId]: list.map((w) => w.channel) } }));
    } catch {
      // Non-fatal; keep existing state.
    }
  },
  toggle: async (repoId, channel) => {
    const key = `${repoId}:${channel}`;
    if (get().busy[key]) return;
    const current = get().byRepo[repoId] ?? [];
    const nextEnabled = !current.includes(channel);
    set((s) => ({ busy: { ...s.busy, [key]: true } }));
    try {
      const updated = await ipc.watchToggle(repoId, channel, nextEnabled);
      set((s) => ({ byRepo: { ...s.byRepo, [repoId]: updated.map((w) => w.channel) } }));
    } finally {
      set((s) => {
        const { [key]: _, ...busy } = s.busy;
        return { busy };
      });
    }
  },
}));
