import { RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Problems } from '@/components/ui/message';
import { checkUpdate, installUpdate } from '@/services/backend';
import { RELEASES } from './releases';
import { BackgroundUpdates } from './BackgroundUpdates';
import { useUpdate } from './useUpdate';
import { WhatsNew } from './WhatsNew';

/** The version in the settings, and the way to a newer one. */
export function VersionRow() {
  const { view, current } = useUpdate();
  const [error, setError] = useState<string | null>(null);
  const [showsNews, setShowsNews] = useState(false);
  const type = view?.status.type;
  const isBusy =
    type === 'checking' ||
    type === 'preparing' ||
    type === 'downloading' ||
    type === 'installing';

  async function run(action: () => Promise<void>) {
    setError(null);
    try {
      await action();
    } catch (reason) {
      setError(String(reason));
    }
  }

  return (
    <>
      <div className="card rows">
        <section className="row flex-wrap">
          <div className="min-w-0 flex-1">
            <h2 className="lab">Unified RGB Control {current ?? '–'}</h2>
            <p className="small muted" role="status">
              {type === 'checking'
                ? t('Looking for a new version…')
                : type === 'preparing' && view?.version
                  ? t('Downloading version {version}', {
                      version: view.version,
                    })
                  : type === 'ready' && view?.version
                    ? t('Version {version} is downloaded', {
                        version: view.version,
                      })
                    : view?.version
                      ? t('Version {version} is available.', {
                          version: view.version,
                        })
                      : type === 'newest'
                        ? t('This is the newest version.')
                        : t('Looks for new versions when it starts.')}
            </p>
          </div>
          <Button variant="ghost" onClick={() => setShowsNews(true)}>
            {t('What is new')}
          </Button>
          {view?.version ? (
            <Button disabled={isBusy} onClick={() => void run(installUpdate)}>
              {type === 'ready' ? t('Restart and update') : t('Update now')}
            </Button>
          ) : (
            <Button
              variant="outline"
              disabled={isBusy}
              onClick={() => void run(checkUpdate)}
            >
              <RefreshCw />
              {t('Look for updates')}
            </Button>
          )}
        </section>
        <BackgroundUpdates />
      </div>
      <Problems problems={error ? [error] : []} />
      {showsNews && (
        <WhatsNew
          releases={RELEASES.slice(0, 1)}
          onClose={() => setShowsNews(false)}
        />
      )}
    </>
  );
}
