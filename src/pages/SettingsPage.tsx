import { useEffect, useState } from 'react';
import { Page } from '@/components/Page';
import { Problems } from '@/components/ui/message';
import { Switch } from '@/components/ui/switch';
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
    <Page title="Settings">
      <div className="flex max-w-205 flex-col gap-4">
        <div className="card rows">
          <div className="row">
            <div className="flex-1">
              <p className="lab">Start with Windows</p>
              <p className="small muted">
                {autostart && !autostart.available
                  ? 'Only the installed app can start with Windows.'
                  : 'The app starts hidden in the tray. Closing the window also keeps it there.'}
              </p>
            </div>
            <Switch
              label="Start with Windows"
              checked={autostart?.enabled ?? false}
              disabled={!canChange}
              onChange={(enabled) => void changeAutostart(enabled)}
            />
          </div>
          <AppearanceSettings key={imports} />
        </div>
        {error && <Problems problems={[error]} />}
        <BackupSettings
          onImported={() => {
            loadAutostart();
            setImports((count) => count + 1);
          }}
        />
        <p className="small muted">Unified RGB Control {version}</p>
      </div>
    </Page>
  );
}
