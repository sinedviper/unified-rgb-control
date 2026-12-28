import { RefreshCw } from 'lucide-react';
import { errorText, t } from '@/i18n';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';
import { Button } from './ui/button';
import { Message } from './ui/message';

/** Something could not be read. Trying again never changes anything. */
export function LoadError({
  title,
  error,
  className,
  onRetry,
}: {
  title: string;
  error: string;
  className?: string;
  onRetry: () => void;
}) {
  return (
    <Message
      kind="error"
      title={title}
      className={className}
      action={
        <Button variant="outline" onClick={onRetry}>
          <RefreshCw />
          {t('Try again')}
        </Button>
      }
    >
      {errorText(error)}
    </Message>
  );
}

/** Nothing while the themes can be read. */
export function ThemesError({ className }: { className?: string }) {
  const { loadError, load } = useProfileStore();
  if (loadError === null) return null;
  return (
    <LoadError
      title={t('Could not read the themes')}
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
      title={t('Could not read the devices')}
      error={error ?? ''}
      onRetry={() => void refresh()}
    />
  );
}
