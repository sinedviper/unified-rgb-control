import { KIND_ICONS } from '@/features/devices/DeviceCard';
import { DeviceList } from '@/features/devices/DeviceList';
import { toHex } from '@/features/lighting/color';
import { Swatch } from '@/features/lighting/Swatch';
import type { ActiveEffect, Device, Rgb } from '@/services/backend';
import { deviceKey, useDeviceStore } from '@/stores/deviceStore';

export function DeviceColors() {
  const devices = useDeviceStore((state) => state.devices);

  return (
    <section className="mt-8">
      <h2 className="mb-3 text-sm font-medium">Devices</h2>
      {devices.length > 0 ? (
        <ul className="divide-y rounded-xl border bg-card">
          {devices.map((device) => (
            <DeviceRow key={deviceKey(device)} device={device} />
          ))}
        </ul>
      ) : (
        // Explains why there are none.
        <DeviceList />
      )}
    </section>
  );
}

function DeviceRow({ device }: { device: Device }) {
  const Icon = KIND_ICONS[device.kind];
  const zones = device.supportsZones
    ? device.zones.filter((zone) => zone.ledCount !== 0)
    : [];

  return (
    <li className="flex flex-wrap items-center gap-x-6 gap-y-2 px-5 py-3.5 text-sm">
      <span className="flex min-w-56 flex-1 items-center gap-3">
        <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden />
        {device.name}
      </span>
      {device.activeMode === 'Off' ? (
        <span className="text-muted-foreground">Off</span>
      ) : zones.length > 0 ? (
        zones.map((zone) => (
          <Color
            key={zone.index}
            label={zone.name}
            color={zone.color}
            brightness={zone.brightness}
            effect={zone.effect}
          />
        ))
      ) : (
        <Color
          color={device.color}
          brightness={device.brightness}
          effect={device.effect}
        />
      )}
    </li>
  );
}

function Color({
  label,
  color,
  brightness,
  effect,
}: {
  label?: string;
  color: Rgb | null;
  brightness: number;
  effect: ActiveEffect | null;
}) {
  return (
    <span className="flex items-center gap-2">
      {label && <span className="text-muted-foreground">{label}</span>}
      {effect ? (
        <>
          {effect.color && <Swatch color={effect.color} />}
          <span>{effect.name}</span>
        </>
      ) : color ? (
        <>
          <Swatch color={color} />
          <span className="tabular-nums">
            {toHex(color)}
            {brightness < 100 && ` · ${brightness}%`}
          </span>
        </>
      ) : (
        <span className="text-muted-foreground">Color unknown</span>
      )}
    </span>
  );
}
