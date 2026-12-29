import { RefreshCw, Unplug } from 'lucide-react';
import { t } from '@/i18n';
import { EmptyState } from '@/components/EmptyState';
import { DevicesError } from '@/components/LoadError';
import { Button } from '@/components/ui/button';
import { themeRig } from '@/features/lamps/rig';
import type { ThemeLight } from '@/services/backend';
import { deviceKey, useDeviceStore } from '@/stores/deviceStore';
import { belongsHere, recallDevice } from '@/stores/knownDevices';
import { useBatteries } from './useBatteries';
import { DeviceCard, MissingCard } from './DeviceCard';
import { DISPLAY, DisplayCard } from './DisplayCard';

/** The connected devices, and those the active theme would light. */
export function DeviceList({ lights }: { lights: ThemeLight[] }) {
  const { status, devices, integrations, lampStates, refresh } =
    useDeviceStore();
  const batteries = useBatteries();

  if (status === 'loading') {
    return (
      <p role="status" className="muted py-16 text-center">
        {t('Looking for devices…')}
      </p>
    );
  }

  const again = (
    <Button onClick={() => void refresh()}>
      <RefreshCw />
      {t('Look again')}
    </Button>
  );
  if (status === 'error') return <DevicesError />;

  const missing = themeRig(lights, devices).filter((device) => device.missing);
  const display = integrations.find((i) => i.id === DISPLAY && belongsHere(i));
  if (devices.length + missing.length === 0 && !display) {
    return (
      <EmptyState icon={Unplug} title={t('No devices found')} action={again}>
        {t(
          'Connect a device or switch it on, then look again. Programs of the makers, such as MSI Center, can hold a device for themselves.',
        )}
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
          battery={batteries.find(
            (b) => b.integrationId === device.integrationId,
          )}
          states={lampStates}
        />
      ))}
      {display && <DisplayCard integration={display} />}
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
