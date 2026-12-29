import { t, tName } from '@/i18n';
import { toHex } from '@/features/lighting/color';
import type {
  Device,
  DeviceKind,
  Lighting,
  LightingTarget,
  Rgb,
  ThemeLight,
} from '@/services/backend';
import { recallDevice } from '@/stores/knownDevices';
import { effectName } from './effects';

/** One zone, or a whole device that has no zones. */
export interface LampInfo {
  key: string;
  /** Empty for a whole device. */
  zone: string;
  /** Null if it is not known. */
  light: Lighting | null;
}

export interface RigDevice {
  key: string;
  /** Null for a missing device. */
  integrationId: string | null;
  name: string;
  kind: DeviceKind;
  /** Part of the theme, but not connected. */
  missing: boolean;
  lamps: LampInfo[];
}

/** 'gone' did not answer or is not connected. */
export type LampState = 'waiting' | 'gone';

const ORDER: DeviceKind[] = [
  'gpu',
  'motherboard',
  'cooler',
  'mouse',
  'keyboard',
  'memory',
  'other',
];
const WHITE: Rgb = [255, 255, 255];

export function lampKey({ integrationId, deviceId, zone }: LightingTarget) {
  return `${integrationId}:${deviceId}/${zone ?? ''}`;
}

/** Every light of a rig still has to be confirmed. */
export function lampStatesOf(rig: RigDevice[]): Record<string, LampState> {
  return Object.fromEntries(
    rig
      .filter((device) => !device.missing)
      .flatMap((device) => device.lamps)
      .filter((lamp) => lamp.light)
      .map((lamp) => [lamp.key, 'waiting']),
  );
}

/** The lamps of a device, or of one of its zones. */
export function lampKeysOf(target: LightingTarget, devices: Device[]) {
  const device = devices.find(
    (d) => d.integrationId === target.integrationId && d.id === target.deviceId,
  );
  if (!device || target.zone !== null) return [lampKey(target)];
  return zonesOf(device).map(({ zone }) => lampKey({ ...target, zone }));
}

function zonesOf(device: Device) {
  if (!device.supportsZones) {
    const { color, brightness, effect } = device;
    return [{ zone: null, name: '', color, brightness, effect }];
  }
  return device.zones
    .filter((zone) => zone.ledCount !== 0)
    .map(({ index, name, color, brightness, effect }) => ({
      zone: index,
      name,
      color,
      brightness,
      effect,
    }));
}

function sorted(rig: RigDevice[]) {
  return rig.sort((a, b) => ORDER.indexOf(a.kind) - ORDER.indexOf(b.kind));
}

/** The names of graphics cards start with words that do not help. */
function shortName({ kind, name, vendor }: Device) {
  return kind === 'gpu'
    ? name.replace(`${vendor} `, '').replace('GeForce ', '')
    : name;
}

function toRigDevice(
  device: Device,
  lightOf: (zone: ReturnType<typeof zonesOf>[number]) => Lighting | null,
): RigDevice {
  const target = { integrationId: device.integrationId, deviceId: device.id };
  return {
    key: `${device.integrationId}:${device.id}`,
    integrationId: device.integrationId,
    name: shortName(device),
    kind: device.kind,
    missing: false,
    lamps: zonesOf(device).map((zone) => ({
      key: lampKey({ ...target, zone: zone.zone }),
      zone: zone.name,
      light: lightOf(zone),
    })),
  };
}

/** What the connected devices show now. */
export function currentRig(devices: Device[]): RigDevice[] {
  return sorted(
    devices
      .filter((device) => device.supportsColor)
      .map((device) =>
        toRigDevice(device, ({ color, brightness, effect }) => {
          const isBlack = color?.every((part) => part === 0);
          if (!effect && (isBlack || (device.activeMode === 'Off' && !color))) {
            return { type: 'off' };
          }
          if (effect) {
            return {
              type: 'effect',
              effect: effect.effect,
              color: effect.color ?? WHITE,
              brightness,
              speed: effect.speed,
            };
          }
          return color && { type: 'static', color, brightness };
        }),
      ),
  );
}

/**
 * What a theme shows, also on devices that are not connected now. Those that
 * were never seen on this PC are left out. Devices are null until they have been
 * read.
 */
export function themeRig(
  lights: ThemeLight[],
  devices: Device[] | null,
): RigDevice[] {
  const lit = (devices ?? []).filter((device) => device.supportsColor);
  const positionOf = (device: Device) =>
    lit.filter((d) => d.name === device.name).indexOf(device);
  const rig = lit
    .map((device) => {
      const position = positionOf(device);
      const own = lights.filter(
        (light) =>
          (light.device ?? device.name) === device.name &&
          (light.position ?? position) === position,
      );
      return toRigDevice(
        device,
        ({ name }) =>
          own.filter(({ zone }) => zone === null || zone === name).at(-1)
            ?.lighting ?? null,
      );
    })
    // A device the theme does not know keeps its light.
    .filter(({ lamps }) => lamps.some(({ light }) => light));

  const missing = new Map<string, RigDevice>();
  for (const { device, position, zone, lighting } of lights) {
    const seen = device !== null && recallDevice(device);
    if (!seen) continue;
    const connected = lit.filter((d) => d.name === device);
    if (position === null ? connected.length > 0 : connected[position]) {
      continue;
    }
    const key = `missing:${device}/${position ?? ''}`;
    const entry = missing.get(key) ?? {
      key,
      integrationId: null,
      name: device,
      kind: seen.kind,
      missing: devices !== null,
      lamps: [],
    };
    entry.lamps.push({
      key: `${key}/${zone ?? ''}`,
      zone: zone ?? '',
      light: lighting,
    });
    missing.set(key, entry);
  }
  return [...sorted(rig), ...missing.values()];
}

export function describeLight(light: Lighting | null) {
  if (!light) return '–';
  switch (light.type) {
    case 'off':
      return t('Off');
    case 'effect':
      return tName(effectName(light.effect));
    case 'static':
      return light.brightness < 100
        ? `${toHex(light.color)} · ${light.brightness}%`
        : toHex(light.color);
  }
}

/** The first color of a theme, for the shine behind its picture. */
export function mainColor(lights: ThemeLight[]): Rgb | null {
  for (const { lighting } of lights) {
    if (lighting.type === 'static') return lighting.color;
    if (
      lighting.type === 'effect' &&
      !['rainbow', 'colorCycle'].includes(lighting.effect)
    ) {
      return lighting.color;
    }
  }
  return null;
}
