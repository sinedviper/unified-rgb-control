import { PageHeader } from '@/components/PageHeader';
import { ActiveTheme } from '@/features/dashboard/ActiveTheme';
import { DeviceColors } from '@/features/dashboard/DeviceColors';
import { SystemLoad } from '@/features/dashboard/SystemLoad';
import { IntegrationList } from '@/features/integrations/IntegrationList';
import { useReadings } from '@/features/system/useReadings';

export function DashboardPage() {
  const readings = useReadings();

  return (
    <>
      <PageHeader
        title="Dashboard"
        description="Your PC, its theme and the colors of its devices."
      />
      <SystemLoad readings={readings} />
      <ActiveTheme readings={readings} />
      <DeviceColors />
      <IntegrationList />
    </>
  );
}
