import { Download, RotateCcw } from 'lucide-react';
import { errorText, t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Message } from '@/components/ui/message';
import { Progress } from '@/components/ui/progress';
import {
  installUpdate,
  postponeUpdate,
  type UpdateView,
} from '@/services/backend';
import { News } from './News';
import type { Release } from './releases';

/** Offers a new version. Nothing while there is none. */
export function UpdateMessage({
  view: { version, status, postponed },
  news,
  className,
}: {
  view: UpdateView;
  news: Release[];
  className?: string;
}) {
  // The state of the update says what went wrong.
  const install = () => void installUpdate().catch(console.error);

  if (!version) return null;
  if (status.type === 'downloading' || status.type === 'installing') {
    const percent = status.type === 'downloading' ? status.percent : 100;
    return (
      <Message
        kind="busy"
        title={
          status.type === 'installing'
            ? t('Installing version {version}', { version })
            : percent === null
              ? t('Downloading version {version}', { version })
              : t('Downloading version {version}, {percent}%', {
                  version,
                  percent,
                })
        }
        className={className}
      >
        <Progress label={t('Update')} value={percent ?? 0} />
        <p className="mt-2">{t('The app closes and opens again by itself.')}</p>
      </Message>
    );
  }
  // Nothing to decide until it is downloaded.
  if (postponed || status.type === 'preparing') return null;
  const isReady = status.type === 'ready';
  if (status.type === 'failed') {
    return (
      <Message
        kind="error"
        title={t('Version {version} could not be installed', { version })}
        className={className}
        onClose={() => void postponeUpdate()}
        action={
          <Button size="sm" variant="outline" onClick={install}>
            {t('Try again')}
          </Button>
        }
      >
        {errorText(status.message)}
      </Message>
    );
  }
  return (
    <Message
      kind="info"
      title={
        isReady
          ? t('Version {version} is downloaded', { version })
          : t('Version {version} is available', { version })
      }
      className={className}
      action={
        <>
          <Button size="sm" onClick={install}>
            {isReady ? <RotateCcw /> : <Download />}
            {isReady ? t('Restart and update') : t('Update now')}
          </Button>
          <Button
            size="sm"
            variant="ghost"
            onClick={() => void postponeUpdate()}
          >
            {t('Later')}
          </Button>
        </>
      }
    >
      {news.length > 0 && (
        <div className="news-box">
          <News releases={news} />
        </div>
      )}
    </Message>
  );
}
