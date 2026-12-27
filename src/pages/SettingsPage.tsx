import { useEffect, useState } from 'react';
import { PageHeader } from '@/components/PageHeader';
import { getAppVersion } from '@/services/backend';

export function SettingsPage() {
  const [version, setVersion] = useState('');

  useEffect(() => {
    getAppVersion().then(setVersion, () => setVersion('Unavailable'));
  }, []);

  return (
    <>
      <PageHeader
        title="Settings"
        description="There are no configurable settings in this version."
      />
      <dl className="flex items-center justify-between rounded-xl border bg-card px-5 py-3.5 text-sm">
        <dt>App version</dt>
        <dd className="text-muted-foreground">{version}</dd>
      </dl>
    </>
  );
}
