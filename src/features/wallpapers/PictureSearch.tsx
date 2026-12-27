import { useState } from 'react';
import { Button } from '@/components/ui/button';
import {
  savePicture,
  searchPictures,
  setSavedWallpaper,
  type SearchSort,
  type WindowsScreen,
} from '@/services/backend';
import { Filter, named, SearchField } from './Filters';
import { SORTS } from './sorts';
import type { Target } from './target';
import { useSearch } from './useSearch';
import { SearchEnd, WallpaperCard, WallpaperGrid } from './WallpaperGrid';

const CATEGORIES = [
  { value: '', label: 'All categories' },
  { value: 'general', label: 'General' },
  { value: 'anime', label: 'Anime' },
  { value: 'people', label: 'People' },
];
// Popular tags of Wallhaven, which has only the three categories above.
const TOPICS = named('All topics', [
  'Abstract',
  'Animals',
  'Cars',
  'Cats',
  'City',
  'Cyberpunk',
  'Dark',
  'Digital art',
  'Fantasy art',
  'Flowers',
  'Forest',
  'Landscape',
  'Minimalism',
  'Motorcycle',
  'Mountains',
  'Movies',
  'Nature',
  'Night',
  'Pixel art',
  'Samurai',
  'Science fiction',
  'Sea',
  'Space',
  'Sunset',
  'Technology',
  'Video games',
  'Winter',
]);
const SIZES = [
  { value: '', label: 'Any size' },
  { value: '1920x1080', label: 'Full HD or larger' },
  { value: '2560x1440', label: '2K or larger' },
  { value: '3840x2160', label: '4K or larger' },
];
const RATIOS = [
  { value: '', label: 'Any shape' },
  { value: '16x9', label: '16:9' },
  { value: '16x10', label: '16:10' },
  { value: '21x9', label: '21:9' },
];

export function PictureSearch({ target }: { target: Target }) {
  const [text, setText] = useState('');
  const [category, setCategory] = useState('');
  const [topic, setTopic] = useState('');
  const [atLeast, setAtLeast] = useState('1920x1080');
  const [ratio, setRatio] = useState('16x9');
  const [sort, setSort] = useState<SearchSort>('best');
  /** Names in the library by the number of the picture. */
  const [saved, setSaved] = useState<Record<string, string>>({});
  const [saving, setSaving] = useState<string | null>(null);
  const { id: profile, busy, run } = target;

  const { items, loadMore, ...rest } = useSearch(
    {
      text,
      category: category || null,
      topic: topic.toLowerCase() || null,
      atLeast: atLeast || null,
      ratio: ratio || null,
      sort,
    },
    searchPictures,
  );

  async function save(id: string, screen: WindowsScreen | null) {
    setSaving(id);
    await run(
      async () => {
        const file = saved[id] ?? (await savePicture(id));
        setSaved((before) => ({ ...before, [id]: file }));
        if (screen) await setSavedWallpaper(profile!, screen, file);
      },
      screen && (screen === 'lock' ? 'Lock screen' : 'Desktop'),
    );
    setSaving(null);
  }

  return (
    <>
      <div className="mb-5 flex flex-wrap gap-3 text-sm">
        <SearchField
          label="Search pictures on Wallhaven"
          value={text}
          onChange={setText}
        />
        <Filter
          label="Category"
          options={CATEGORIES}
          value={category}
          onChange={setCategory}
        />
        <Filter
          label="Topic"
          options={TOPICS}
          value={topic}
          onChange={setTopic}
        />
        <Filter
          label="Size"
          options={SIZES}
          value={atLeast}
          onChange={setAtLeast}
        />
        <Filter
          label="Shape"
          options={RATIOS}
          value={ratio}
          onChange={setRatio}
        />
        <Filter
          label="Sort by"
          options={SORTS}
          value={sort}
          onChange={(value) => setSort(value as SearchSort)}
        />
      </div>
      <p className="mb-5 text-sm text-muted-foreground">
        Pictures from wallhaven.cc. English words find the most. Everything you
        save or set is added to My wallpapers.
      </p>
      <WallpaperGrid>
        {items.map(({ id, preview, resolution }) => (
          <WallpaperCard
            key={id}
            preview={preview}
            title={resolution.replace('x', ' × ')}
            detail={saving === id ? 'Downloading…' : `wallhaven.cc/w/${id}`}
          >
            <Button
              size="sm"
              variant="outline"
              disabled={busy || profile === null}
              onClick={() => void save(id, 'desktop')}
            >
              Desktop
            </Button>
            <Button
              size="sm"
              variant="outline"
              disabled={busy || profile === null}
              onClick={() => void save(id, 'lock')}
            >
              Lock screen
            </Button>
            <Button
              size="sm"
              variant="ghost"
              disabled={busy || id in saved}
              onClick={() => void save(id, null)}
            >
              {id in saved ? 'Saved' : 'Save'}
            </Button>
          </WallpaperCard>
        ))}
      </WallpaperGrid>
      <SearchEnd {...rest} count={items.length} onMore={loadMore} />
    </>
  );
}
