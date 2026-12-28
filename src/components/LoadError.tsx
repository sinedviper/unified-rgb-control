import { RefreshCw } from 'lucide-react';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';
import { Button } from './ui/button';
import { Message } from './ui/message';

/** Something could not be read. Trying again never changes anything. */
export function LoadError({
  what,
  error,
  className,
  onRetry,
}: {
  /** For example "the fans". */
  what: string;
  error: string;
  className?: string;
  onRetry: () => void;
}) {
  return (
    <Message
      kind="error"
      title={`Could not read ${what}`}
      className={className}
      action={
        <Button variant="outline" onClick={onRetry}>
          <RefreshCw />
          Try again
        </Button>
      }
    >
      {error}
    </Message>
  );
}

/** Nothing while the themes can be read. */
export function ThemesError({ className }: { className?: string }) {
  const { loadError, load } = useProfileStore();
  if (loadError === null) return null;
  return (
    <LoadError
      what="the themes"
      error={loadError}
      className={className}
      onRetry={() => void load()}
    />
  );
}

/** Nothing while the devices can be read. */
export function DevicesError() {
  const { status, error, refresh } = useDeviceStore();
  if (status !== 'error') return null;
  return (
    <LoadError
      what="the devices"
      error={error ?? ''}
      onRetry={() => void refresh()}
    />
  );
}
