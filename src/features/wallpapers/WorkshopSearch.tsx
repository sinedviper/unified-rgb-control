import { ExternalLink, Users } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { formatNumber, t, tName } from '@/i18n';
import { Button } from '@/components/ui/button';
import {
  getWorkshopFiles,
  openInSteam,
  searchWorkshop,
  setEnginePicture,
  setEngineWallpaper,
  type SearchSort,
} from '@/services/backend';
import { Filter, named } from './Filters';
import { GENRES, SORTS } from './options';
import { ScreenButton, TAKING_PICTURE } from './ScreenButton';
import type { Target } from './target';
import { useSearch } from './useSearch';
import { SearchEnd, WallpaperCard, WallpaperGrid } from './WallpaperGrid';

const INSTALL_CHECK_MS = 5000;

// These are the tags of the Workshop of Wallpaper Engine.
const TYPES = named('All types', ['Video', 'Scene', 'Web']);
const RESOLUTIONS = named('Any resolution', [
  '1920 x 1080',
  '2560 x 1440',
  '3840 x 2160',
]);

export function WorkshopSearch({
  target,
  text,
  onClear,
}: {
  target: Target;
  text: string;
  onClear: () => void;
}) {
  /** Gives its picture to the lock screen. */
  const [working, setWorking] = useState<string | null>(null);
  const [type, setType] = useState('');
  const [genre, setGenre] = useState('');
  const [resolution, setResolution] = useState('');
  const [sort, setSort] = useState<SearchSort>('best');
  const [installed, setInstalled] = useState<Record<string, string>>({});
  /** Opened in Steam to subscribe. */
  const [opened, setOpened] = useState<string[]>([]);
  const { id: profile, busy, run } = target;

  const tags = [type, genre, resolution].filter(Boolean);
  const { items, loadMore, ...rest } = useSearch(
    { text, tags, sort },
    searchWorkshop,
  );

  const check = useCallback(
    () => getWorkshopFiles().then(setInstalled, () => undefined),
    [],
  );
  useEffect(() => void check(), [check]);

  const waiting = opened.some((id) => !installed[id]);
  useEffect(() => {
    if (!waiting) return;
    const timer = window.setInterval(() => void check(), INSTALL_CHECK_MS);
    return () => window.clearInterval(timer);
  }, [waiting, check]);

  return (
    <>
      <div className="mb-4 flex flex-wrap gap-2.5">
        <Filter
          label={t('Type')}
          options={TYPES}
          value={type}
          onChange={setType}
        />
        <Filter
          label={t('Genre')}
          options={GENRES}
          value={genre}
          onChange={setGenre}
        />
        <Filter
          label={t('Resolution')}
          options={RESOLUTIONS}
          value={resolution}
          onChange={setResolution}
        />
        <Filter
          label={t('Sort by')}
          options={SORTS}
          value={sort}
          onChange={(value) => setSort(value as SearchSort)}
        />
      </div>
      <p className="small muted mb-4">
        {t(
          'Press Get in Steam and subscribe there. When Steam has downloaded the wallpaper, you can set it here. Wallpaper Engine has to be running.',
        )}
      </p>
      <WallpaperGrid>
        {items.map(({ id, title, preview, tags, subscriptions }) => {
          const file = installed[id];
          return (
            <WallpaperCard
              key={id}
              preview={preview}
              icon={Users}
              title={title}
              detail={[
                t('Subscribers: {count}', {
                  count: formatNumber(subscriptions),
                }),
                ...tags
                  .filter((tag) => tag !== 'Wallpaper' && tag !== 'Everyone')
                  .map(tName),
              ].join(', ')}
              busy={working === id && t(TAKING_PICTURE)}
            >
              {file ? (
                <>
                  <ScreenButton
                    screen="desktop"
                    disabled={busy || profile === null}
                    onClick={() =>
                      void run(
                        () => setEngineWallpaper(profile!, file),
                        'moving',
                      )
                    }
                  />
                  <ScreenButton
                    screen="lock"
                    disabled={busy || profile === null}
                    onClick={async () => {
                      setWorking(id);
                      await run(
                        () => setEnginePicture(profile!, 'lock', file),
                        'lock',
                      );
                      setWorking(null);
                    }}
                  />
                </>
              ) : (
                <Button
                  size="sm"
                  variant="outline"
                  disabled={busy}
                  onClick={() => {
                    setOpened([...opened, id]);
                    void run(() => openInSteam(id), null);
                  }}
                >
                  <ExternalLink />
                  {opened.includes(id)
                    ? t('Waiting for Steam…')
                    : t('Get in Steam')}
                </Button>
              )}
            </WallpaperCard>
          );
        })}
      </WallpaperGrid>
      <SearchEnd
        {...rest}
        site={t('The Steam Workshop')}
        text={text}
        note={t('Your own wallpapers still work.')}
        count={items.length}
        onMore={loadMore}
        onClear={text ? onClear : undefined}
      />
    </>
  );
}
