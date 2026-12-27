import { useEffect, useState } from 'react';
import { PageHeader } from '@/components/PageHeader';
import { AppearanceSettings } from '@/features/settings/AppearanceSettings';
import { BackupSettings } from '@/features/settings/BackupSettings';
import {
  getAppVersion,
  getAutostart,
  setAutostart,
  type Autostart,
} from '@/services/backend';

export function SettingsPage() {
  const [version, setVersion] = useState('');
  const [autostart, setAutostartState] = useState<Autostart | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** Loads the appearance again after an import. */
  const [imports, setImports] = useState(0);

  useEffect(() => {
    getAppVersion().then(setVersion, () => setVersion('Unavailable'));
    loadAutostart();
  }, []);

  function loadAutostart() {
    getAutostart().then(setAutostartState, (reason) =>
      setError(String(reason)),
    );
  }

  async function changeAutostart(enabled: boolean) {
    setError(null);
    try {
      await setAutostart(enabled);
      setAutostartState(await getAutostart());
    } catch (reason) {
      setError(String(reason));
    }
  }

  const canChange = autostart?.available || autostart?.enabled;

  return (
    <>
      <PageHeader
        title="Settings"
        description="Closing the window keeps the app running in the tray."
      />
      <div className="divide-y rounded-xl border bg-card text-sm">
        <label className="flex items-center justify-between gap-4 px-5 py-3.5">
          <span>
            Start with Windows
            <span className="mt-1 block text-muted-foreground">
              {autostart && !autostart.available
                ? 'Only the installed app can start with Windows.'
                : 'The app starts hidden in the tray.'}
            </span>
            {error && (
              <span role="alert" className="mt-1 block text-destructive">
                {error}
              </span>
            )}
          </span>
          <input
            type="checkbox"
            className="size-4 accent-primary"
            checked={autostart?.enabled ?? false}
            disabled={!canChange}
            onChange={(event) => void changeAutostart(event.target.checked)}
          />
        </label>
        <dl className="flex items-center justify-between px-5 py-3.5">
          <dt>App version</dt>
          <dd className="text-muted-foreground">{version}</dd>
        </dl>
      </div>
      <AppearanceSettings key={imports} />
      <BackupSettings
        onImported={() => {
          loadAutostart();
          setImports((count) => count + 1);
        }}
      />
    </>
  );
}
