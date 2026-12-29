import { RefreshCw } from 'lucide-react';
import { useEffect, useState } from 'react';
import { t } from '@/i18n';
import { Page } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { DeviceList } from '@/features/devices/DeviceList';
import { DISPLAY } from '@/features/devices/DisplayCard';
import {
  IntegrationList,
  needsAttention,
} from '@/features/integrations/IntegrationList';
import { useDeviceStore } from '@/stores/deviceStore';
import { belongsHere } from '@/stores/knownDevices';
import { useProfileStore } from '@/stores/profileStore';

export function DevicesPage() {
  const { integrations, refresh } = useDeviceStore();
  const { data, load } = useProfileStore();
  const [looking, setLooking] = useState(false);
  const theme = data?.profiles.find((p) => p.id === data.active);

  useEffect(() => {
    void load();
  }, [load]);

  return (
    <Page
      title={t('Devices')}
      actions={
        <Button
          variant="outline"
          disabled={looking}
          onClick={async () => {
            setLooking(true);
            await refresh();
            setLooking(false);
          }}
        >
          <RefreshCw />
          {t('Look again')}
        </Button>
      }
    >
      <div className="flex flex-col gap-6">
        <IntegrationList
          title={t('Needs your attention')}
          integrations={integrations.filter(needsAttention)}
        />
        <DeviceList lights={theme?.lights ?? []} />
        <IntegrationList
          title={t('Connections')}
          integrations={integrations.filter(
            (i) => !needsAttention(i) && belongsHere(i) && i.id !== DISPLAY,
          )}
        />
      </div>
    </Page>
  );
}
