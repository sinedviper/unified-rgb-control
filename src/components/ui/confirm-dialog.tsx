import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';

/** Asks before something is removed for good. */
export function ConfirmDialog({
  title,
  action,
  busy,
  children,
  onConfirm,
  onClose,
}: {
  title: string;
  action: string;
  busy: boolean;
  children: React.ReactNode;
  onConfirm: () => Promise<unknown>;
  onClose: () => void;
}) {
  return (
    <Dialog
      title={title}
      onClose={onClose}
      footer={
        <>
          <Button data-first variant="outline" onClick={onClose}>
            {t('Cancel')}
          </Button>
          <Button
            variant="destructive"
            disabled={busy}
            onClick={async () => {
              await onConfirm();
              onClose();
            }}
          >
            <span className="max-w-50 truncate">{action}</span>
          </Button>
        </>
      }
    >
      <div className="muted">{children}</div>
    </Dialog>
  );
}
