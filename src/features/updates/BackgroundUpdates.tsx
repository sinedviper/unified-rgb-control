import { useEffect, useState } from 'react';
import { t } from '@/i18n';
import { Problems } from '@/components/ui/message';
import { Switch } from '@/components/ui/switch';
import { getBackgroundUpdates, setBackgroundUpdates } from '@/services/backend';

/** Whether new versions are downloaded without asking. */
export function BackgroundUpdates() {
  const [enabled, setEnabled] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getBackgroundUpdates().then(setEnabled, (reason: unknown) =>
      setError(String(reason)),
    );
  }, []);

  async function change(next: boolean) {
    setError(null);
    try {
      await setBackgroundUpdates(next);
      setEnabled(next);
    } catch (reason) {
      setError(String(reason));
    }
  }

  return (
    <div className="row flex-wrap">
      <div className="min-w-0 flex-1">
        <p className="lab">{t('Download updates in the background')}</p>
        <p className="small muted">
          {t('The app only asks to restart once a new version is downloaded.')}
        </p>
      </div>
      <Switch
        label={t('Download updates in the background')}
        checked={enabled ?? false}
        disabled={enabled === null}
        onChange={(next) => void change(next)}
      />
      <Problems problems={error ? [error] : []} />
    </div>
  );
}
