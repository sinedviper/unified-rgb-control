import { create } from 'zustand';
import { lampStatesOf, themeRig } from '@/features/lamps/rig';
import {
  applyProfile,
  createProfile,
  getProfiles,
  restoreProfileLighting,
  updateProfileLighting,
  type Profile,
  type Profiles,
} from '@/services/backend';
import { useDeviceStore } from './deviceStore';
import { ownProblems } from './knownDevices';

interface ProfileState {
  /** Null until loaded. */
  data: Profiles | null;
  /** Why the themes could not be read. */
  loadError: string | null;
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
  /** Goes back to the lights of the active theme. */
  undoLights: (id: number) => Promise<void>;
  /** The new theme is active, because the devices show its lights. */
  create: (name: string) => Promise<boolean>;
}

function message(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

function withoutForeign(problems: string[], theme: Profile | undefined) {
  const names = theme?.lights.flatMap(({ device }) => device ?? []) ?? [];
  return ownProblems(problems, names);
}

/** Marks the lamps that a theme will change. */
function waitForLights(theme: Profile | undefined) {
  const { devices } = useDeviceStore.getState();
  const lampStates = lampStatesOf(themeRig(theme?.lights ?? [], devices));
  useDeviceStore.setState({ lampStates });
  return lampStates;
}

/** After a theme has changed the lights. */
async function showNewLights(worked: boolean) {
  if (worked) useDeviceStore.setState({ unsavedLights: false, failed: null });
  await useDeviceStore.getState().refresh();
  useDeviceStore.getState().stopWaiting();
  useDeviceStore.setState(({ lightsVersion }) => ({
    lightsVersion: lightsVersion + 1,
  }));
}

export const useProfileStore = create<ProfileState>((set, get) => ({
  data: null,
  loadError: null,
  problems: [],
  busy: null,
  applying: null,
  partial: null,
  asking: null,

  load: async () => {
    try {
      set({ data: await getProfiles(), loadError: null });
    } catch (error) {
      set({ loadError: message(error) });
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
    const lampStates = waitForLights(theme);
    set({
      asking: null,
      partial: null,
      applying: { id, lights: Object.keys(lampStates).length },
    });
    let problems: string[] = [];
    const worked = await get().run(id, async () => {
      problems = withoutForeign(await applyProfile(id), theme);
    });
    await showNewLights(worked);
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

  undoLights: async (id) => {
    if (get().busy !== null) return;
    const theme = get().data?.profiles.find((p) => p.id === id);
    waitForLights(theme);
    const worked = await get().run(id, async () =>
      withoutForeign(await restoreProfileLighting(id), theme),
    );
    await showNewLights(worked);
  },

  create: async (name) => {
    const worked = await get().run('new', () => createProfile(name));
    if (worked) useDeviceStore.setState({ unsavedLights: false });
    return worked;
  },
}));
