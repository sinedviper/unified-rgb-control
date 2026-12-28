import {
  CircuitBoard,
  Cpu,
  Fan,
  Gpu,
  Keyboard,
  MemoryStick,
  Mouse,
  type LucideIcon,
} from 'lucide-react';
import { Link } from 'react-router';
import { Button } from '@/components/ui/button';
import { Swatch } from '@/features/lighting/Swatch';
import type { Device, DeviceKind } from '@/services/backend';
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

export function DeviceCard({ device }: { device: Device }) {
  const Icon = KIND_ICONS[device.kind];
  const zones = device.zones.filter(
    (zone) => zone.ledCount !== 0 || zone.maxLedCount !== null,
  );

  return (
    <li className="card flex flex-col p-5">
      <div className="flex items-start justify-between">
        <Icon className="size-5 text-muted-foreground" aria-hidden />
        {device.color && !device.supportsZones && (
          <Swatch color={device.color} />
        )}
      </div>
      <h3 className="lab mt-4">{device.name}</h3>
      <p className="mt-0.5 text-sm text-muted-foreground">{device.vendor}</p>
      <dl className="mt-4 space-y-1 border-t pt-4 text-sm">
        <div className="flex justify-between gap-4">
          <dt className="text-muted-foreground">Mode</dt>
          <dd>{device.effect?.name ?? device.activeMode ?? 'Unknown'}</dd>
        </div>
        {zones.map((zone) => (
          <div
            key={zone.name}
            className="flex items-center justify-between gap-4"
          >
            <dt className="text-muted-foreground">{zone.name}</dt>
            <dd className="flex items-center gap-2.5 tabular-nums">
              {zone.maxLedCount !== null ? (
                <LedCountInput
                  key={zone.ledCount}
                  device={device}
                  zone={zone}
                  max={zone.maxLedCount}
                />
              ) : (
                zone.ledCount !== null &&
                `${zone.ledCount} ${zone.ledCount === 1 ? 'LED' : 'LEDs'}`
              )}
              {device.supportsZones && zone.color && zone.ledCount !== 0 && (
                <Swatch color={zone.color} />
              )}
            </dd>
          </div>
        ))}
      </dl>
      {device.kind === 'mouse' && (
        <Button asChild variant="outline" className="mt-4">
          <Link to="/devices/mouse">
            <Mouse />
            DPI and buttons
          </Link>
        </Button>
      )}
    </li>
  );
}
