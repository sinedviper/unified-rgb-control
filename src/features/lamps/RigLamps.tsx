import { cn } from 'cn';
import { t, tName } from '@/i18n';
import { Battery } from '@/features/devices/Battery';
import { KIND_ICONS } from '@/features/devices/DeviceCard';
import type { DeviceBattery } from '@/services/backend';
import { Lamp } from './Lamps';
import { describeLight, type LampState, type RigDevice } from './rig';

type LampStates = Record<string, LampState>;

function stateOf(device: RigDevice, key: string, states: LampStates) {
  return device.missing ? 'gone' : states[key];
}

/** One lamp per zone of all devices, side by side. */
export function RigStrip({
  rig,
  states = {},
  play,
}: {
  rig: RigDevice[];
  states?: LampStates;
  play?: boolean;
}) {
  const lamps = rig.flatMap((device) =>
    device.lamps.map((lamp) => ({ ...lamp, device })),
  );
  const label = lamps
    .map(({ device, zone, light }) => {
      const name = [device.name, tName(zone)].filter(Boolean).join(' ');
      return `${name}: ${device.missing ? t('not connected') : describeLight(light)}`;
    })
    .join(', ');
  return (
    <div className="rig" role="img" aria-label={label}>
      {lamps.map(({ key, light, device }) => (
        <Lamp
          key={key}
          light={light}
          state={stateOf(device, key, states)}
          columns={5}
          play={play}
        />
      ))}
    </div>
  );
}

/** What a device is, and the light of each of its zones. */
export function DeviceLine({
  device,
  states,
  battery,
}: {
  device: RigDevice;
  states: LampStates;
  battery: DeviceBattery | undefined;
}) {
  const Icon = KIND_ICONS[device.kind];
  // Its zones would all say the same.
  const lamps = device.missing
    ? [{ ...device.lamps[0], zone: '' }]
    : device.lamps;
  return (
    <li className="dev">
      <Icon className="ic" aria-hidden />
      <div className="min-w-0">
        <p className="truncate" title={device.name}>
          {device.name}
        </p>
        <Battery battery={battery} />
      </div>
      <div className={cn('zones', lamps.length > 2 && 'many')}>
        {lamps.map(({ key, zone, light }) => {
          const state = stateOf(device, key, states);
          const text = device.missing
            ? t('Not connected')
            : state === 'gone'
              ? t('No answer')
              : state === 'waiting'
                ? t('Waiting')
                : describeLight(light);
          return (
            <div
              key={key}
              title={[tName(zone), text].filter(Boolean).join(': ')}
            >
              <Lamp
                light={light}
                state={state}
                columns={lamps.length > 1 ? 9 : 24}
              />
              <p className="cap tn muted">
                <span className="truncate">{tName(zone)}</span>
                <span className={cn('shrink-0', !state && 'v')}>{text}</span>
              </p>
            </div>
          );
        })}
      </div>
    </li>
  );
}
