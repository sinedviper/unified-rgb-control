import { t, tName } from '@/i18n';
import { currentRig, lampKey, type RigDevice } from '@/features/lamps/rig';
import type {
  Device,
  EffectInfo,
  Lighting,
  LightingTarget,
  Rgb,
} from '@/services/backend';
import { deviceKey } from '@/stores/deviceStore';

/** Something to light: everything, one device or one of its zones. */
export interface LightOption {
  key: string;
  label: string;
  kind: 'all' | 'device' | 'zone';
  /** The lamps this changes. */
  rig: RigDevice[];
  targets: (LightingTarget & { name: string; effects: EffectInfo[] })[];
}

export function buildOptions(devices: Device[]): LightOption[] {
  const rig = currentRig(devices);
  const options = rig.flatMap((shown): LightOption[] => {
    const device = devices.find((d) => deviceKey(d) === shown.key)!;
    const target = { integrationId: device.integrationId, deviceId: device.id };
    const zones = device.supportsZones
      ? device.zones.filter((zone) => zone.ledCount !== 0)
      : [];
    return [
      {
        key: shown.key,
        label: shown.name,
        kind: 'device',
        rig: [shown],
        targets: [
          { ...target, zone: null, name: shown.name, effects: device.effects },
        ],
      },
      ...zones.map((zone): LightOption => {
        const key = lampKey({ ...target, zone: zone.index });
        return {
          key,
          label: tName(zone.name),
          kind: 'zone',
          rig: [{ ...shown, lamps: shown.lamps.filter((l) => l.key === key) }],
          targets: [
            {
              ...target,
              zone: zone.index,
              name: `${shown.name}, ${tName(zone.name)}`,
              effects: zone.effects,
            },
          ],
        };
      }),
    ];
  });
  return [
    {
      key: 'all',
      label: t('All devices'),
      kind: 'all',
      rig,
      targets: options
        .filter((option) => option.kind === 'device')
        .flatMap((option) => option.targets),
    },
    ...options,
  ];
}

export interface Look {
  isOff: boolean;
  /**
   * Null for a fixed color, undefined if the lamps are off, not known or show
   * different things.
   */
  effect: string | null | undefined;
  color: Rgb;
  brightness: number;
  speed: number;
}

function effectOf(light: Lighting | null) {
  if (light?.type === 'effect') return light.effect;
  return light?.type === 'static' ? null : undefined;
}

/** What the lamps of an option show now. */
export function lookOf({ rig }: LightOption): Look {
  const lights = rig.flatMap(({ lamps }) => lamps.map(({ light }) => light));
  const effects = new Set(lights.map(effectOf));
  const lit = lights.find((light) => light && light.type !== 'off');
  const shown = lit && lit.type !== 'off' ? lit : null;
  return {
    isOff: lights.length > 0 && lights.every((light) => light?.type === 'off'),
    effect: effects.size === 1 ? [...effects][0] : undefined,
    color: shown?.color ?? [255, 255, 255],
    brightness: shown?.brightness ?? 100,
    speed: shown?.type === 'effect' ? shown.speed : 50,
  };
}
