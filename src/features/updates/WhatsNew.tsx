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
      title={`What is new in version ${releases[0].version}`}
      width={540}
      onClose={onClose}
      footer={
        <Button data-first onClick={onClose}>
          Close
        </Button>
      }
    >
      <News releases={releases} />
    </Dialog>
  );
}
