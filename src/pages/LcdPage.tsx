import { CircleAlert, Monitor } from 'lucide-react';
import { useEffect } from 'react';
import { Link } from 'react-router';
import { EmptyState } from '@/components/EmptyState';
import { PageHeader } from '@/components/PageHeader';
import { Button } from '@/components/ui/button';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

export function LcdPage() {
  const lcd = useDeviceStore((state) =>
    state.integrations.find((i) => i.id === 'ocypus-lcd'),
  );
  const { data, load } = useProfileStore();

  useEffect(() => {
    void load();
  }, [load]);

  const profile = data?.profiles.find((p) => p.id === data.active);
  const toProfiles = (
    <Button asChild variant="outline" size="sm">
      <Link to="/profiles">Open profiles</Link>
    </Button>
  );

  return (
    <>
      <PageHeader
        title="LCD Display"
        description="Ocypus Sigma L24 Pro cooler display."
      />
      {lcd?.message ? (
        <EmptyState icon={CircleAlert} title="The display is not available">
          <p role="alert">{lcd.message}</p>
        </EmptyState>
      ) : profile?.picture ? (
        <figure className="mx-auto w-80 text-center">
          <img
            src={profile.picture}
            alt="Picture on the display"
            className="aspect-4/3 w-full rounded-xl border object-cover"
          />
          <figcaption className="mt-4 mb-5 text-sm text-muted-foreground">
            From the profile {profile.name}. It is shown while this app is
            running.
          </figcaption>
          {toProfiles}
        </figure>
      ) : (
        <EmptyState icon={Monitor} title="No picture" action={toProfiles}>
          <p>Add a picture to a profile and apply it to show it here.</p>
        </EmptyState>
      )}
    </>
  );
}
