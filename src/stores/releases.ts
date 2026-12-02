import { create } from "zustand";
import * as ipc from "../ipc/commands";
import type { ReleaseList } from "../ipc/types";

interface ReleasesState {
  byRepo: Record<number, ReleaseList>;
  errors: Record<number, string>;
  refreshing: Record<number, boolean>;
  /** Cached list first (instant), then a network revalidation. */
  load: (repoId: number) => Promise<void>;
  refresh: (repoId: number, force?: boolean) => Promise<void>;
}

export const useReleases = create<ReleasesState>((set, get) => ({
  byRepo: {},
  errors: {},
  refreshing: {},
  load: async (repoId) => {
    if (!get().byRepo[repoId]) {
      const cached = await ipc.releasesGet(repoId).catch(() => null);
      if (cached) set((s) => ({ byRepo: { ...s.byRepo, [repoId]: cached } }));
    }
    await get().refresh(repoId, false);
  },
  refresh: async (repoId, force = false) => {
    if (get().refreshing[repoId]) return;
    set((s) => ({ refreshing: { ...s.refreshing, [repoId]: true } }));
    try {
      const fresh = await ipc.releasesRefresh(repoId, force);
      set((s) => {
        const { [repoId]: _, ...errors } = s.errors;
        return { byRepo: { ...s.byRepo, [repoId]: fresh }, errors };
      });
    } catch (e) {
      set((s) => ({ errors: { ...s.errors, [repoId]: String(e) } }));
    } finally {
      set((s) => ({ refreshing: { ...s.refreshing, [repoId]: false } }));
    }
  },
}));
