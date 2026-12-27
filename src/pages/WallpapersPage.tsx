import { useEffect, useState } from 'react';
import { PageHeader } from '@/components/PageHeader';
import { Button } from '@/components/ui/button';
import {
  ProfileSelect,
  useSelectedProfile,
} from '@/features/profiles/ProfileSelect';
import { PictureSearch } from '@/features/wallpapers/PictureSearch';
import { SavedWallpapers } from '@/features/wallpapers/SavedWallpapers';
import type { Target } from '@/features/wallpapers/target';
import { WorkshopSearch } from '@/features/wallpapers/WorkshopSearch';
import { useProfileStore } from '@/stores/profileStore';

const TABS = [
  { label: 'My wallpapers', Content: SavedWallpapers },
  { label: 'Steam Workshop', Content: WorkshopSearch },
  { label: 'Find pictures', Content: PictureSearch },
];

export function WallpapersPage() {
  const { data, problems, busy, load, run } = useProfileStore();
  const [tab, setTab] = useState(0);
  const [done, setDone] = useState<string | null>(null);

  useEffect(() => {
    void load();
  }, [load]);

  const profile = useSelectedProfile(data);
  const target: Target = {
    id: profile?.id ?? null,
    busy: busy !== null,
    run: async (action, screen) => {
      setDone(null);
      const worked = await run(profile?.id ?? 'new', action);
      if (worked && screen && profile) {
        setDone(
          profile.id === data?.active
            ? `${screen} changed and saved in ${profile.name}.`
            : `${screen} saved in ${profile.name}. Apply the profile to see it.`,
        );
      }
      return worked;
    },
  };
  const { Content } = TABS[tab];

  return (
    <>
      <PageHeader
        title="Wallpapers"
        description="Your saved wallpapers, and new ones for the desktop and lock screen."
      />
      {data && profile && <ProfileSelect data={data} selected={profile.id} />}
      {data && !profile && (
        <p className="mb-5 text-sm text-muted-foreground">
          Create a profile to set wallpapers. You can already save them.
        </p>
      )}
      <div className="mb-5 flex gap-2" role="group" aria-label="Source">
        {TABS.map(({ label }, index) => (
          <Button
            key={label}
            size="sm"
            variant={index === tab ? 'secondary' : 'ghost'}
            aria-pressed={index === tab}
            onClick={() => setTab(index)}
          >
            {label}
          </Button>
        ))}
      </div>
      <Content target={target} />
      {(problems.length > 0 || done) && (
        <div
          role={problems.length > 0 ? 'alert' : 'status'}
          className={`sticky bottom-4 mt-6 rounded-xl border bg-popover px-4 py-3 text-sm shadow-lg ${problems.length > 0 ? 'border-destructive/50' : ''}`}
        >
          {problems.length > 0 ? problems.join(' ') : done}
        </div>
      )}
    </>
  );
}
