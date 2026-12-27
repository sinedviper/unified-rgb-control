import { PageHeader } from '@/components/PageHeader';
import { DeviceList } from '@/features/devices/DeviceList';
import { IntegrationList } from '@/features/integrations/IntegrationList';

export function DashboardPage() {
  return (
    <>
      <PageHeader
        title="Dashboard"
        description="Your RGB devices and their current state."
      />
      <DeviceList />
      <IntegrationList />
    </>
  );
}
