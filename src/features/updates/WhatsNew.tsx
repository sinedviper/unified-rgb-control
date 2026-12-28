import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { News } from './News';
import type { Release } from './releases';

export function WhatsNew({
  releases,
  onClose,
}: {
  releases: Release[];
  onClose: () => void;
}) {
  if (releases.length === 0) return null;
  return (
    <Dialog
      title={t('What is new in version {version}', {
        version: releases[0].version,
      })}
      width={540}
      onClose={onClose}
      footer={
        <Button data-first onClick={onClose}>
          {t('Close')}
        </Button>
      }
    >
      <News releases={releases} />
    </Dialog>
  );
}
