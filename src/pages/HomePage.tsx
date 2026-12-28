import { Page } from '@/components/Page';
import { ActiveTheme } from '@/features/dashboard/ActiveTheme';
import { DeviceColors } from '@/features/dashboard/DeviceColors';
import { SystemLoad } from '@/features/dashboard/SystemLoad';
import { useReadings } from '@/features/system/useReadings';

export function HomePage() {
  const readings = useReadings();

  return (
    <Page title="Home">
      <ActiveTheme readings={readings} />
      <DeviceColors />
      <SystemLoad readings={readings} />
    </Page>
  );
}
