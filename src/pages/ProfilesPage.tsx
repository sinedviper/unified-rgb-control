import { SwatchBook } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';
import { PageHeader } from '@/components/PageHeader';

export function ProfilesPage() {
  return (
    <>
      <PageHeader
        title="Profiles"
        description="Saved lighting setups you can switch between."
      />
      <EmptyState icon={SwatchBook} title="No profiles">
        <p>Saving profiles will be available once lighting control works.</p>
      </EmptyState>
    </>
  );
}
