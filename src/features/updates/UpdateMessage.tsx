import { Download } from 'lucide-react';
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
            ? `Installing version ${version}`
            : `Downloading version ${version}${percent === null ? '' : `, ${percent}%`}`
        }
        className={className}
      >
        <Progress label="Update" value={percent ?? 0} />
        <p className="mt-2">The app closes and opens again by itself.</p>
      </Message>
    );
  }
  if (postponed) return null;
  if (status.type === 'failed') {
    return (
      <Message
        kind="error"
        title={`Version ${version} could not be installed`}
        className={className}
        onClose={() => void postponeUpdate()}
        action={
          <Button size="sm" variant="outline" onClick={install}>
            Try again
          </Button>
        }
      >
        {status.message}
      </Message>
    );
  }
  return (
    <Message
      kind="info"
      title={`Version ${version} is available`}
      className={className}
      action={
        <>
          <Button size="sm" onClick={install}>
            <Download />
            Update now
          </Button>
          <Button
            size="sm"
            variant="ghost"
            onClick={() => void postponeUpdate()}
          >
            Later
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
