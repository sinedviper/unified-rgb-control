import { CircleAlert, CircuitBoard } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';
import { Button } from '@/components/ui/button';
import { deviceKey, useDeviceStore } from '@/stores/deviceStore';
import { DeviceCard } from './DeviceCard';

export function DeviceList() {
  const { status, error, devices, integrations, refresh } = useDeviceStore();

  if (status === 'loading') {
    return (
      <p
        role="status"
        className="py-16 text-center text-sm text-muted-foreground"
      >
        Loading devices…
      </p>
    );
  }

  if (status === 'error') {
    return (
      <EmptyState
        icon={CircleAlert}
        title="Could not load devices"
        action={
          <Button variant="outline" size="sm" onClick={() => void refresh()}>
            Try again
          </Button>
        }
      >
        <p role="alert">{error}</p>
      </EmptyState>
    );
  }

  if (devices.length === 0) {
    const problems = integrations.filter((i) => i.message !== null);
    return (
      <EmptyState icon={CircuitBoard} title="No devices">
        {problems.length > 0 ? (
          problems.map((i) => <p key={i.id}>{i.message}</p>)
        ) : (
          <p>OpenRGB is connected but reports no devices.</p>
        )}
      </EmptyState>
    );
  }

  return (
    <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {devices.map((device) => (
        <DeviceCard key={deviceKey(device)} device={device} />
      ))}
    </ul>
  );
}
