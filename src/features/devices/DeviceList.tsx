import { CircleAlert, RefreshCw, Unplug } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';
import { Button } from '@/components/ui/button';
import { themeRig } from '@/features/lamps/rig';
import type { ThemeLight } from '@/services/backend';
import { deviceKey, useDeviceStore } from '@/stores/deviceStore';
import { recallDevice } from '@/stores/knownDevices';
import { DeviceCard, MissingCard } from './DeviceCard';

/** The connected devices, and those the active theme would light. */
export function DeviceList({ lights }: { lights: ThemeLight[] }) {
  const { status, error, devices, lampStates, refresh } = useDeviceStore();

  if (status === 'loading') {
    return (
      <p role="status" className="muted py-16 text-center">
        Looking for devices…
      </p>
    );
  }

  const again = (
    <Button onClick={() => void refresh()}>
      <RefreshCw />
      Look again
    </Button>
  );
  if (status === 'error') {
    return (
      <EmptyState
        icon={CircleAlert}
        title="Could not read the devices"
        action={again}
      >
        <p role="alert">{error}</p>
      </EmptyState>
    );
  }

  const missing = themeRig(lights, devices).filter((device) => device.missing);
  if (devices.length + missing.length === 0) {
    return (
      <EmptyState icon={Unplug} title="No devices found" action={again}>
        Connect a device or switch it on, then look again. Programs of the
        makers, such as MSI Center, can hold a device for themselves.
      </EmptyState>
    );
  }

  // The motherboard has the tallest card, which is the first of the grid.
  const isTall = ({ kind }: { kind: string }) => kind === 'motherboard';
  const sorted = [
    ...devices.filter(isTall),
    ...devices.filter((device) => !isTall(device)),
  ];
  return (
    <ul className="dgrid">
      {sorted.map((device) => (
        <DeviceCard
          key={deviceKey(device)}
          device={device}
          states={lampStates}
        />
      ))}
      {missing.map(({ key, name, kind }) => (
        <MissingCard
          key={key}
          name={name}
          kind={kind}
          vendor={recallDevice(name)?.vendor}
        />
      ))}
    </ul>
  );
}
