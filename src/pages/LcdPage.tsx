import { Monitor } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';
import { PageHeader } from '@/components/PageHeader';

export function LcdPage() {
  return (
    <>
      <PageHeader
        title="LCD Display"
        description="Ocypus Sigma L24 Pro cooler display."
      />
      <EmptyState icon={Monitor} title="LCD control is not available">
        <p>
          The display protocol has not been verified. Nothing is sent to the
          display until it is.
        </p>
      </EmptyState>
    </>
  );
}
