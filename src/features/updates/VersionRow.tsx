import { RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { Problems } from '@/components/ui/message';
import { checkUpdate, installUpdate } from '@/services/backend';
import { RELEASES } from './releases';
import { useUpdate } from './useUpdate';
import { WhatsNew } from './WhatsNew';

/** The version in the settings, and the way to a newer one. */
export function VersionRow() {
  const { view, current } = useUpdate();
  const [error, setError] = useState<string | null>(null);
  const [showsNews, setShowsNews] = useState(false);
  const type = view?.status.type;
  const isBusy =
    type === 'checking' || type === 'downloading' || type === 'installing';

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
      <section className="card row flex-wrap">
        <div className="min-w-0 flex-1">
          <h2 className="lab">Unified RGB Control {current ?? '–'}</h2>
          <p className="small muted" role="status">
            {type === 'checking'
              ? 'Looking for a new version…'
              : view?.version
                ? `Version ${view.version} is available.`
                : type === 'newest'
                  ? 'This is the newest version.'
                  : 'Looks for new versions when it starts.'}
          </p>
        </div>
        <Button variant="ghost" onClick={() => setShowsNews(true)}>
          What is new
        </Button>
        {view?.version ? (
          <Button disabled={isBusy} onClick={() => void run(installUpdate)}>
            Update now
          </Button>
        ) : (
          <Button
            variant="outline"
            disabled={isBusy}
            onClick={() => void run(checkUpdate)}
          >
            <RefreshCw />
            Look for updates
          </Button>
        )}
      </section>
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
