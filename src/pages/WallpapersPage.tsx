import { useEffect, useState } from 'react';
import { useSearchParams } from 'react-router';
import { Page } from '@/components/Page';
import { Choice } from '@/components/ui/choice';
import { Message, Problems } from '@/components/ui/message';
import { ThemeSelect } from '@/features/profiles/ThemeSelect';
import { PictureSearch } from '@/features/wallpapers/PictureSearch';
import { SavedWallpapers } from '@/features/wallpapers/SavedWallpapers';
import type { Target } from '@/features/wallpapers/target';
import { WorkshopSearch } from '@/features/wallpapers/WorkshopSearch';
import { useProfileStore } from '@/stores/profileStore';

const TABS = [
  { value: 0, label: 'My wallpapers', Content: SavedWallpapers },
  { value: 1, label: 'Steam Workshop', Content: WorkshopSearch },
  { value: 2, label: 'Find pictures', Content: PictureSearch },
];

export function WallpapersPage() {
  const { data, problems, busy, load, run } = useProfileStore();
  const [done, setDone] = useState<string | null>(null);

  useEffect(() => {
    void load();
  }, [load]);

  const [params, setParams] = useSearchParams();
  const [tab, setTab] = useState(params.get('find') === 'pictures' ? 2 : 0);
  const wanted = Number(params.get('theme')) || data?.active;
  const profile =
    data?.profiles.find((p) => p.id === wanted) ?? data?.profiles[0];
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
            : `${screen} saved in ${profile.name}. Apply the theme to see it.`,
        );
      }
      return worked;
    },
  };
  const { Content } = TABS[tab];

  return (
    <Page
      title="Wallpapers"
      actions={
        data &&
        profile && (
          <>
            <span className="muted">For theme</span>
            <ThemeSelect
              label="For theme"
              data={data}
              selected={profile.id}
              onChange={(id) =>
                setParams({ theme: String(id) }, { replace: true })
              }
            />
          </>
        )
      }
    >
      {data && !profile && (
        <p className="muted mb-4">
          Create a theme to set wallpapers. You can already save them.
        </p>
      )}
      <div className="mb-4">
        <Choice
          legend="Where to look"
          hideLegend
          options={TABS}
          value={tab}
          onChange={setTab}
        />
      </div>
      <Content target={target} />
      {(problems.length > 0 || done) && (
        <div className="sticky bottom-0 mt-6 ml-auto max-w-105">
          {problems.length > 0 ? (
            <Problems problems={problems} className="shadow-pop" />
          ) : (
            <Message
              kind="ok"
              title={done ?? ''}
              className="shadow-pop"
              onClose={() => setDone(null)}
            />
          )}
        </div>
      )}
    </Page>
  );
}
