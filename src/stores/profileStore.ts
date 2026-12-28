import { create } from 'zustand';
import { lampStatesOf, themeRig } from '@/features/lamps/rig';
import {
  applyProfile,
  createProfile,
  getProfiles,
  updateProfileLighting,
  type Profile,
  type Profiles,
} from '@/services/backend';
import { useDeviceStore } from './deviceStore';

interface ProfileState {
  /** Null until loaded. */
  data: Profiles | null;
  /** What went wrong with the last change. */
  problems: string[];
  /** The profile being changed, "new", or null when idle. */
  busy: Profile['id'] | 'new' | null;
  /** The theme that is being applied, and how many lights have to answer. */
  applying: { id: number; lights: number } | null;
  /** A theme that is on, but not completely. */
  partial: { id: number; problems: string[] } | null;
  /** Waits until the user has decided about unsaved lights. */
  asking: number | null;
  load: () => Promise<void>;
  /** Asks first if that would lose lights the user has not saved. */
  apply: (id: number) => Promise<void>;
  applyNow: (id: number) => Promise<void>;
  cancelApply: () => void;
  closePartial: () => void;
  /** Runs a change and reloads. Resolves to whether it worked. */
  run: (
    busy: ProfileState['busy'],
    action: () => Promise<string[] | void>,
  ) => Promise<boolean>;
  /** Keeps the current lights in a theme. */
  saveLights: (id: number) => Promise<boolean>;
  /** The new theme is active, because the devices show its lights. */
  create: (name: string) => Promise<boolean>;
}

function message(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

export const useProfileStore = create<ProfileState>((set, get) => ({
  data: null,
  problems: [],
  busy: null,
  applying: null,
  partial: null,
  asking: null,

  load: async () => {
    try {
      set({ data: await getProfiles() });
    } catch (error) {
      set({ problems: [message(error)] });
    }
  },

  run: async (busy, action) => {
    set({ busy, problems: [] });
    let worked = true;
    try {
      set({ problems: (await action()) ?? [] });
    } catch (error) {
      worked = false;
      set({ problems: [message(error)] });
    }
    await get().load();
    set({ busy: null });
    return worked;
  },

  apply: async (id) => {
    const active = get().data?.active ?? null;
    if (
      active !== null &&
      active !== id &&
      useDeviceStore.getState().unsavedLights
    ) {
      set({ asking: id });
    } else {
      await get().applyNow(id);
    }
  },

  applyNow: async (id) => {
    if (get().busy !== null) return;
    const theme = get().data?.profiles.find((p) => p.id === id);
    const { devices, refresh } = useDeviceStore.getState();
    const lampStates = lampStatesOf(themeRig(theme?.lights ?? [], devices));
    useDeviceStore.setState({ lampStates });
    set({
      asking: null,
      partial: null,
      applying: { id, lights: Object.keys(lampStates).length },
    });
    let problems: string[] = [];
    const worked = await get().run(id, async () => {
      problems = await applyProfile(id);
    });
    if (worked) useDeviceStore.setState({ unsavedLights: false });
    await refresh();
    useDeviceStore.getState().stopWaiting();
    set({
      applying: null,
      partial: problems.length > 0 ? { id, problems } : null,
    });
  },

  cancelApply: () => set({ asking: null }),
  closePartial: () => set({ partial: null }),

  saveLights: async (id) => {
    const worked = await get().run(id, () => updateProfileLighting(id));
    if (worked && id === get().data?.active) {
      useDeviceStore.setState({ unsavedLights: false });
    }
    return worked;
  },

  create: async (name) => {
    const worked = await get().run('new', () => createProfile(name));
    if (worked) useDeviceStore.setState({ unsavedLights: false });
    return worked;
  },
}));
