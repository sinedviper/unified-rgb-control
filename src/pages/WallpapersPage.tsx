import { Plus } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link, useSearchParams } from 'react-router';
import { t, tOptions, type Text } from '@/i18n';
import { ThemesError } from '@/components/LoadError';
import { Page } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { Choice } from '@/components/ui/choice';
import { Message, Problems } from '@/components/ui/message';
import { ThemeSelect } from '@/features/profiles/ThemeSelect';
import { Filter, SearchField } from '@/features/wallpapers/Filters';
import { PictureSearch } from '@/features/wallpapers/PictureSearch';
import { SavedWallpapers, TYPES } from '@/features/wallpapers/SavedWallpapers';
import type { Target } from '@/features/wallpapers/target';
import { SCREENS } from '@/features/wallpapers/ScreenButton';
import { useEngine } from '@/features/wallpapers/useEngine';
import { WorkshopSearch } from '@/features/wallpapers/WorkshopSearch';
import { addWallpapers, getProfileDesktop } from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';

const TABS: { value: number; label: Text; search: Text }[] = [
  { value: 0, label: 'My wallpapers', search: 'Search my wallpapers' },
  { value: 1, label: 'Steam Workshop', search: 'Search the Workshop' },
  {
    value: 2,
    label: 'Find pictures',
    search: 'Search wallhaven.cc, best in English',
  },
];

export function WallpapersPage() {
  const { data, problems, busy, load, run } = useProfileStore();
  const [done, setDone] = useState<string | null>(null);

  useEffect(() => {
    void load();
  }, [load]);

  const [params, setParams] = useSearchParams();
  const hasEngine = useEngine();
  const tabs = TABS.filter(({ value }) => hasEngine || value !== 1);
  const [chosenTab, setTab] = useState(
    { workshop: 1, pictures: 2 }[params.get('find') ?? ''] ?? 0,
  );
  const tab = tabs.some(({ value }) => value === chosenTab) ? chosenTab : 0;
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
        const name = screen === 'moving' ? 'Moving wallpaper' : SCREENS[screen];
        const covered =
          screen === 'desktop' &&
          (await getProfileDesktop(profile.id).catch(() => null))?.moving;
        const text =
          profile.id === data?.active
            ? t('{screen} changed and saved in {name}.', {
                screen: t(name),
                name: profile.name,
              })
            : t('{screen} saved in {name}. Apply the theme to see it.', {
                screen: t(name),
                name: profile.name,
              });
        setDone(
          covered
            ? `${text} ${t('The moving wallpaper of the theme covers this picture.')}`
            : text,
        );
      }
      return worked;
    },
  };
  const [text, setText] = useState('');
  const [type, setType] = useState('');
  /** Reads the wallpapers again. */
  const [added, setAdded] = useState(0);

  return (
    <Page
      title={t('Wallpapers')}
      actions={
        data &&
        profile && (
          <>
            <span className="muted">{t('For theme')}</span>
            <ThemeSelect
              label={t('For theme')}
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
      <ThemesError className="mb-4" />
      {data && !profile && (
        <Message
          kind="info"
          title={t('Wallpapers belong to a theme')}
          className="mb-4"
          action={
            <Button asChild variant="outline">
              <Link to="/themes">{t('Go to Themes')}</Link>
            </Button>
          }
        >
          {t(
            'Create a theme first, then set its desktop and lock screen here. You can already save pictures.',
          )}
        </Message>
      )}
      <div className="mb-4 flex flex-wrap items-center gap-2.5">
        <Choice
          legend={t('Where to look')}
          hideLegend
          options={tOptions(tabs)}
          value={tab}
          onChange={(next) => {
            setTab(next);
            setText('');
          }}
        />
        <SearchField
          label={t(TABS[tab].search)}
          value={text}
          onChange={setText}
        />
        {tab === 0 && (
          <>
            {hasEngine && (
              <Filter
                label={t('Type')}
                options={TYPES}
                value={type}
                onChange={setType}
              />
            )}
            <Button
              disabled={target.busy}
              onClick={async () => {
                await target.run(addWallpapers, null);
                setAdded(added + 1);
              }}
            >
              <Plus />
              {t('Add pictures')}
            </Button>
          </>
        )}
      </div>
      {tab === 0 && (
        <SavedWallpapers
          key={added}
          target={target}
          text={text}
          type={hasEngine ? type : ''}
          hasEngine={hasEngine}
          onClear={() => {
            setText('');
            setType('');
          }}
          onFind={() => setTab(2)}
        />
      )}
      {tab === 1 && (
        <WorkshopSearch
          target={target}
          text={text}
          onClear={() => setText('')}
        />
      )}
      {tab === 2 && (
        <PictureSearch
          target={target}
          text={text}
          onClear={() => setText('')}
        />
      )}
      {(problems.length > 0 || done) && (
        <div className="toast">
          {problems.length > 0 ? (
            <Problems problems={problems} />
          ) : (
            <Message
              kind="ok"
              title={done ?? ''}
              onClose={() => setDone(null)}
            />
          )}
        </div>
      )}
    </Page>
  );
}
