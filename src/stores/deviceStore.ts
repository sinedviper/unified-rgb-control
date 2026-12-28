import { create } from 'zustand';
import { lampKeysOf, type LampState } from '@/features/lamps/rig';
import {
  applyLighting,
  getDeviceSnapshot,
  type Device,
  type Integration,
  type Lighting,
  type LightAnswer,
  type LightingTarget,
} from '@/services/backend';
import { rememberDevices } from './knownDevices';

interface Change {
  targets: LightingTarget[];
  lighting: Lighting;
}

interface DeviceState {
  status: 'loading' | 'ready' | 'error';
  error: string | null;
  devices: Device[];
  integrations: Integration[];
  /** The devices that rejected the last lighting change. */
  failed: (Change & { names: string[]; messages: string[] }) | null;
  /** Lamps that are waiting for an answer or did not get one. */
  lampStates: Record<string, LampState>;
  /** Whether the devices show lights that are not in the active theme. */
  unsavedLights: boolean;
  /** Increases when a theme has replaced the lights. */
  lightsVersion: number;
  answer: (answer: LightAnswer) => void;
  stopWaiting: () => void;
  refresh: () => Promise<void>;
  apply: (targets: LightingTarget[], lighting: Lighting) => Promise<void>;
  /** Repeats what did not work. */
  retry: () => Promise<void>;
}

export function deviceKey(device: Device) {
  return `${device.integrationId}:${device.id}`;
}

/** Null until the devices have been read for the first time. */
export function useKnownDevices() {
  return useDeviceStore(({ status, devices }) =>
    status === 'loading' ? null : devices,
  );
}

function errorMessage(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

// Dragging in the color picker produces changes faster than hardware accepts
// them, so only the newest waiting change is kept.
let applying = false;
let waiting: Change | null = null;

export const useDeviceStore = create<DeviceState>((set, get) => ({
  status: 'loading',
  error: null,
  devices: [],
  integrations: [],
  failed: null,
  lampStates: {},
  unsavedLights: false,
  lightsVersion: 0,

  answer: ({ worked, ...target }) =>
    set(({ lampStates, devices }) => {
      const next = { ...lampStates };
      for (const key of lampKeysOf(target, devices)) {
        if (worked) delete next[key];
        else next[key] = 'gone';
      }
      return { lampStates: next };
    }),

  stopWaiting: () =>
    set(({ lampStates }) => ({
      lampStates: Object.fromEntries(
        Object.entries(lampStates).filter(([, state]) => state !== 'waiting'),
      ),
    })),

  refresh: async () => {
    try {
      const { devices, integrations } = await getDeviceSnapshot();
      rememberDevices(devices);
      set({ status: 'ready', error: null, devices, integrations });
    } catch (error) {
      set({
        status: 'error',
        error: errorMessage(error),
        devices: [],
        integrations: [],
      });
    }
  },

  apply: async (targets, lighting) => {
    waiting = { targets, lighting };
    if (applying) return;
    applying = true;
    try {
      while (waiting) {
        const change: Change = waiting;
        waiting = null;
        const rejected: LightingTarget[] = [];
        const messages: string[] = [];
        for (const target of change.targets) {
          try {
            await applyLighting(target, change.lighting);
            set({ unsavedLights: true });
            get().answer({ ...target, worked: true });
          } catch (error) {
            get().answer({ ...target, worked: false });
            rejected.push(target);
            messages.push(errorMessage(error));
          }
        }
        const names = rejected.map(
          ({ integrationId, deviceId }) =>
            get().devices.find(
              (d) => d.integrationId === integrationId && d.id === deviceId,
            )?.name ?? deviceId,
        );
        set({
          failed:
            rejected.length > 0
              ? {
                  targets: rejected,
                  lighting: change.lighting,
                  names,
                  messages,
                }
              : null,
        });
      }
    } finally {
      applying = false;
    }
    await get().refresh();
  },

  retry: async () => {
    const { failed, apply } = get();
    if (failed) await apply(failed.targets, failed.lighting);
  },
}));
