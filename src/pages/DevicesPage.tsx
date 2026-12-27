import { PageHeader } from '@/components/PageHeader';
import { DeviceList } from '@/features/devices/DeviceList';

export function DevicesPage() {
  return (
    <>
      <PageHeader
        title="Devices"
        description="Detected hardware and per-device settings."
      />
      <DeviceList />
    </>
  );
}
