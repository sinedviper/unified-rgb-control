import {
  CircuitBoard,
  Cpu,
  Fan,
  Gpu,
  Keyboard,
  MemoryStick,
  Mouse,
  Unplug,
  type LucideIcon,
} from 'lucide-react';
import { Link } from 'react-router';
import { t, tName } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Lamp } from '@/features/lamps/Lamps';
import {
  currentRig,
  describeLight,
  lampKey,
  type LampState,
} from '@/features/lamps/rig';
import type { Device, DeviceBattery, DeviceKind } from '@/services/backend';
import { Battery } from './Battery';
import { LedCountInput } from './LedCountInput';

export const KIND_ICONS: Record<DeviceKind, LucideIcon> = {
  motherboard: CircuitBoard,
  memory: MemoryStick,
  gpu: Gpu,
  cooler: Fan,
  keyboard: Keyboard,
  mouse: Mouse,
  other: Cpu,
};

/** A device and its light now. */
export function DeviceCard({
  device,
  battery,
  states,
}: {
  device: Device;
  battery: DeviceBattery | undefined;
  states: Record<string, LampState>;
}) {
  const lamps = currentRig([device])[0]?.lamps ?? [];
  const hasCounts = device.zones.some((zone) => zone.maxLedCount !== null);

  return (
    <li className="card tile">
      <Head kind={device.kind} name={device.name} vendor={device.vendor}>
        <Battery battery={battery} className="h-6" />
      </Head>
      {hasCounts ? (
        <div className="flex flex-col gap-2">
          {device.zones.map((zone) => {
            const key = lampKey({
              integrationId: device.integrationId,
              deviceId: device.id,
              zone: zone.index,
            });
            const lamp = lamps.find((l) => l.key === key);
            return (
              <div
                key={zone.index}
                className="flex min-h-8 items-center gap-3"
                title={lamp && describeLight(lamp.light)}
              >
                <span className="w-16 truncate">{tName(zone.name)}</span>
                <span className="min-w-0 flex-1">
                  {zone.ledCount === 0 ? (
                    <span className="small muted">
                      {t('Nothing connected')}
                    </span>
                  ) : (
                    lamp && <Lamp light={lamp.light} state={states[key]} />
                  )}
                </span>
                {zone.maxLedCount !== null && (
                  <LedCountInput
                    key={zone.ledCount}
                    device={device}
                    zone={zone}
                    max={zone.maxLedCount}
                  />
                )}
              </div>
            );
          })}
          <p className="small muted">
            {t(
              'The board cannot count its LEDs. Enter how many are connected, or 0 for none.',
            )}
          </p>
        </div>
      ) : lamps.length > 0 ? (
        <div className="zones">
          {lamps.map(({ key, zone, light }) => (
            <div key={key}>
              <Lamp light={light} state={states[key]} columns={16} />
              <p className="cap">
                <span className="muted truncate">
                  {tName(zone) || t('Lighting')}
                </span>
                <span className="tn shrink-0">
                  {states[key] === 'gone'
                    ? t('No answer')
                    : describeLight(light)}
                </span>
              </p>
            </div>
          ))}
        </div>
      ) : (
        <p className="small muted">{t('No lights that can be changed.')}</p>
      )}
      {device.name === MOUSE_WITH_SETUP && <MouseLink />}
    </li>
  );
}

/** A device that a theme lights, but that does not answer. */
export function MissingCard({
  name,
  kind,
  vendor,
}: {
  name: string;
  kind: DeviceKind;
  vendor: string | undefined;
}) {
  return (
    <li className="card tile">
      <Head kind={kind} name={name} vendor={vendor}>
        <span className="tag">
          <Unplug aria-hidden />
          {t('Not connected')}
        </span>
      </Head>
      <div className="zones">
        <div>
          <Lamp light={null} state="gone" />
          <p className="cap">
            <span className="muted">{t('Lighting')}</span>–
          </p>
        </div>
      </div>
      {name === MOUSE_WITH_SETUP && <MouseLink />}
    </li>
  );
}

function Head({
  kind,
  name,
  vendor,
  children,
}: {
  kind: DeviceKind;
  name: string;
  vendor: string | undefined;
  children?: React.ReactNode;
}) {
  const Icon = KIND_ICONS[kind];
  return (
    <div className="flex items-start gap-3">
      <Icon className="size-5.5 shrink-0 stroke-[1.75]" aria-hidden />
      <div className="min-w-0 flex-1">
        <h2 className="lab">{name}</h2>
        {vendor && <p className="small muted">{tName(vendor)}</p>}
      </div>
      {children}
    </div>
  );
}

/** DPI and buttons are only known for this mouse. */
const MOUSE_WITH_SETUP = 'PRO 2 LIGHTSPEED';

function MouseLink() {
  return (
    <Button asChild variant="outline">
      <Link to="/devices/mouse">
        <Mouse />
        {t('DPI and buttons')}
      </Link>
    </Button>
  );
}
