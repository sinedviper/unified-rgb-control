import { Page } from '@/components/Page';
import { DeviceList } from '@/features/devices/DeviceList';
import { IntegrationList } from '@/features/integrations/IntegrationList';

export function DevicesPage() {
  return (
    <Page title="Devices">
      <DeviceList />
      <IntegrationList />
    </Page>
  );
}
