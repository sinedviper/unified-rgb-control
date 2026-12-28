import { cn } from 'cn';
import { Check, ImageOff, RefreshCw, Search } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { errorText, t } from '@/i18n';
import { EmptyState } from '@/components/EmptyState';
import { Button } from '@/components/ui/button';
import { Message } from '@/components/ui/message';

export function WallpaperGrid({ children }: { children: React.ReactNode }) {
  return <ul className="wgrid">{children}</ul>;
}

export function WallpaperCard({
  preview,
  icon: Icon,
  title,
  detail,
  used,
  busy,
  children,
}: {
  preview: string | null;
  icon: LucideIcon;
  title: string;
  detail: string;
  /** Where the theme shows it, for example "Desktop". */
  used?: string;
  /** What is happening to it now. */
  busy?: string | false;
  /** Buttons, shown when the card is pointed at or has the focus. */
  children: React.ReactNode;
}) {
  return (
    <li className={cn('wcard', busy && 'busy')}>
      <div className="shot">
        {preview ? (
          <img src={preview} alt="" loading="lazy" />
        ) : (
          <ImageOff className="ic muted" aria-hidden />
        )}
        {used && (
          <span className="tag on absolute top-2.5 left-2.5">
            <Check aria-hidden />
            {used}
          </span>
        )}
        <div className="acts">
          {busy ? (
            <span role="status" className="small">
              {busy}
            </span>
          ) : (
            children
          )}
        </div>
      </div>
      <h2 className="lab mt-2 truncate px-0.5" title={title}>
        {title}
      </h2>
      <p className="small muted flex items-center gap-1.5 px-0.5">
        <Icon className="ic size-3.5" aria-hidden />
        <span className="truncate" title={detail}>
          {detail}
        </span>
      </p>
    </li>
  );
}

/** Stands in for the first cards while they are loading. */
export function LoadingCards() {
  return (
    <div className="wgrid" role="status" aria-label={t('Loading')}>
      {Array.from({ length: 8 }, (_, index) => (
        <div key={index}>
          <div className="skel aspect-video rounded-lg" />
          <div className="skel mt-3 h-3.5 w-3/5" />
          <div className="skel mt-2 h-3 w-2/5" />
        </div>
      ))}
    </div>
  );
}

export function NothingFound({
  text,
  onClear,
  children,
}: {
  /** What was searched for. */
  text: string;
  /** Without it, there is nothing to clear. */
  onClear?: () => void;
  /** More buttons. */
  children?: React.ReactNode;
}) {
  return (
    <EmptyState
      icon={Search}
      title={
        text.trim()
          ? t('Nothing found for “{text}”', { text: text.trim() })
          : t('Nothing found')
      }
      action={
        <div className="flex flex-wrap justify-center gap-2">
          {onClear && (
            <Button variant="outline" onClick={onClear}>
              {t('Clear search')}
            </Button>
          )}
          {children}
        </div>
      }
    >
      {t('Check the spelling, or use fewer filters.')}
    </EmptyState>
  );
}

/** What is shown below the results of a search. */
export function SearchEnd({
  site,
  text,
  count,
  more,
  loading,
  error,
  note,
  onMore,
  onClear,
}: {
  /** Where it looks, for example "wallhaven.cc". */
  site: string;
  text: string;
  count: number;
  more: boolean;
  loading: boolean;
  error: string | null;
  /** What still works after an error. */
  note?: string;
  onMore: () => void;
  onClear?: () => void;
}) {
  if (loading) {
    if (count === 0) return <LoadingCards />;
    return (
      <p role="status" className="muted mt-6 text-center">
        {t('Searching…')}
      </p>
    );
  }
  if (error) {
    return (
      <Message
        kind="error"
        title={t('{site} did not answer', { site })}
        className={cn(count > 0 && 'mt-6')}
        action={
          <Button variant="outline" onClick={onMore}>
            <RefreshCw />
            {t('Try again')}
          </Button>
        }
      >
        {errorText(error)} {note}
      </Message>
    );
  }
  if (count === 0) return <NothingFound text={text} onClear={onClear} />;
  if (!more) return null;
  return (
    <div className="mt-6 text-center">
      <Button variant="outline" onClick={onMore}>
        {t('Show more')}
      </Button>
    </div>
  );
}
