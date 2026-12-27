import { create } from 'zustand';
import {
  applyProfile,
  getProfiles,
  type Profile,
  type Profiles,
} from '@/services/backend';
import { useDeviceStore } from './deviceStore';

interface ProfileState {
  /** Null until loaded. */
  data: Profiles | null;
  /** What went wrong with the last action. */
  problems: string[];
  /** The profile being changed, "new", or null when idle. */
  busy: Profile['id'] | 'new' | null;
  load: () => Promise<void>;
  apply: (id: number) => Promise<void>;
  /** Runs a change and reloads. Resolves to whether it worked. */
  run: (
    busy: ProfileState['busy'],
    action: () => Promise<string[] | void>,
  ) => Promise<boolean>;
  /** Applies the last used profile once, if the user turned that on. */
  applyStartProfile: () => Promise<void>;
}

let startHandled = false;

export const useProfileStore = create<ProfileState>((set, get) => ({
  data: null,
  problems: [],
  busy: null,

  load: async () => {
    try {
      set({ data: await getProfiles() });
    } catch (error) {
      set({
        problems: [error instanceof Error ? error.message : String(error)],
      });
    }
  },

  run: async (busy, action) => {
    set({ busy, problems: [] });
    let worked = true;
    try {
      set({ problems: (await action()) ?? [] });
    } catch (error) {
      worked = false;
      set({
        problems: [error instanceof Error ? error.message : String(error)],
      });
    }
    await get().load();
    set({ busy: null });
    return worked;
  },

  apply: async (id) => {
    await get().run(id, () => applyProfile(id));
    await useDeviceStore.getState().refresh();
  },

  applyStartProfile: async () => {
    if (startHandled) return;
    startHandled = true;
    await get().load();
    const data = get().data;
    if (data?.applyOnStart && data.active !== null) {
      await get().apply(data.active);
    }
  },
}));
