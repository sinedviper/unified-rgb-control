import { useCallback, useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import {
  getWorkshopFiles,
  openInSteam,
  searchWorkshop,
  setEngineWallpaper,
  type SearchSort,
} from '@/services/backend';
import { Filter, named, SearchField } from './Filters';
import { SORTS } from './sorts';
import type { Target } from './target';
import { useSearch } from './useSearch';
import { SearchEnd, WallpaperCard, WallpaperGrid } from './WallpaperGrid';

const INSTALL_CHECK_MS = 5000;

// These are the tags of the Workshop of Wallpaper Engine.
const TYPES = named('All types', ['Video', 'Scene', 'Web']);
const GENRES = named('All genres', [
  'Abstract',
  'Animal',
  'Anime',
  'Cartoon',
  'CGI',
  'Cyberpunk',
  'Fantasy',
  'Game',
  'Girls',
  'Guys',
  'Landscape',
  'Medieval',
  'Memes',
  'MMD',
  'Music',
  'Nature',
  'Pixel art',
  'Relaxing',
  'Retro',
  'Sci-Fi',
  'Sports',
  'Technology',
  'Television',
  'Vehicle',
]);
const RESOLUTIONS = named('Any resolution', [
  '1920 x 1080',
  '2560 x 1440',
  '3840 x 2160',
]);

export function WorkshopSearch({ target }: { target: Target }) {
  const [text, setText] = useState('');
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
      <div className="mb-5 flex flex-wrap gap-3 text-sm">
        <SearchField
          label="Search the Steam Workshop"
          value={text}
          onChange={setText}
        />
        <Filter label="Type" options={TYPES} value={type} onChange={setType} />
        <Filter
          label="Genre"
          options={GENRES}
          value={genre}
          onChange={setGenre}
        />
        <Filter
          label="Resolution"
          options={RESOLUTIONS}
          value={resolution}
          onChange={setResolution}
        />
        <Filter
          label="Sort by"
          options={SORTS}
          value={sort}
          onChange={(value) => setSort(value as SearchSort)}
        />
      </div>
      <p className="mb-5 text-sm text-muted-foreground">
        Press Get in Steam and subscribe there. When Steam has downloaded the
        wallpaper, you can set it here. Wallpaper Engine has to be running.
      </p>
      <WallpaperGrid>
        {items.map(({ id, title, preview, tags, subscriptions }) => {
          const file = installed[id];
          return (
            <WallpaperCard
              key={id}
              preview={preview}
              title={title}
              detail={`${subscriptions.toLocaleString('en')} subscribers, ${tags
                .filter((tag) => tag !== 'Wallpaper' && tag !== 'Everyone')
                .join(', ')}`}
            >
              {file ? (
                <Button
                  size="sm"
                  disabled={busy || profile === null}
                  onClick={() =>
                    void run(
                      () => setEngineWallpaper(profile!, file),
                      'Desktop',
                    )
                  }
                >
                  Desktop
                </Button>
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
                  {opened.includes(id) ? 'Waiting for Steam…' : 'Get in Steam'}
                </Button>
              )}
            </WallpaperCard>
          );
        })}
      </WallpaperGrid>
      <SearchEnd {...rest} count={items.length} onMore={loadMore} />
    </>
  );
}
