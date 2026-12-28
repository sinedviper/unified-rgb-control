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
  /** Whether the change is a theme being applied. */
  applying: boolean;
  load: () => Promise<void>;
  apply: (id: number) => Promise<void>;
  /** Runs a change and reloads. Resolves to whether it worked. */
  run: (
    busy: ProfileState['busy'],
    action: () => Promise<string[] | void>,
  ) => Promise<boolean>;
}

export const useProfileStore = create<ProfileState>((set, get) => ({
  data: null,
  problems: [],
  busy: null,
  applying: false,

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
    set({ applying: true });
    await get().run(id, () => applyProfile(id));
    set({ applying: false });
    await useDeviceStore.getState().refresh();
  },
}));
