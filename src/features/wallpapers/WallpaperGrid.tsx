import { ImageOff } from 'lucide-react';
import { Button } from '@/components/ui/button';

export function WallpaperGrid({ children }: { children: React.ReactNode }) {
  return <ul className="grid grid-cols-2 gap-4 lg:grid-cols-3">{children}</ul>;
}

export function WallpaperCard({
  preview,
  title,
  detail,
  children,
}: {
  preview: string | null;
  title: string;
  detail: string;
  children: React.ReactNode;
}) {
  return (
    <li className="flex flex-col overflow-hidden rounded-xl border bg-card">
      {preview ? (
        <img
          src={preview}
          alt=""
          loading="lazy"
          className="aspect-video w-full bg-background object-cover"
        />
      ) : (
        <span className="flex aspect-video items-center justify-center bg-background text-muted-foreground">
          <ImageOff className="size-6" strokeWidth={1.5} aria-hidden />
        </span>
      )}
      <div className="flex flex-1 flex-col p-3">
        <h3 className="truncate text-sm font-medium" title={title}>
          {title}
        </h3>
        <p
          className="mt-0.5 truncate text-xs text-muted-foreground"
          title={detail}
        >
          {detail}
        </p>
        <div className="mt-3 flex flex-1 flex-wrap items-end gap-2">
          {children}
        </div>
      </div>
    </li>
  );
}

/** What is shown below the results of a search. */
export function SearchEnd({
  count,
  more,
  loading,
  error,
  onMore,
}: {
  count: number;
  more: boolean;
  loading: boolean;
  error: string | null;
  onMore: () => void;
}) {
  return (
    <div className="mt-6 flex flex-col items-center gap-3 text-sm">
      {error && <p role="alert">{error}</p>}
      <p role="status" className="text-muted-foreground">
        {loading
          ? 'Searching…'
          : count === 0 && !error
            ? 'Nothing found. Try other words or fewer filters.'
            : ''}
      </p>
      {!loading && more && (
        <Button variant="outline" onClick={onMore}>
          {error ? 'Try again' : 'Show more'}
        </Button>
      )}
    </div>
  );
}
