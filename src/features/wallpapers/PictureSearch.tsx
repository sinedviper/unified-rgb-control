import { Check, Download, Image } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import {
  savePicture,
  searchPictures,
  setSavedWallpaper,
  type SearchSort,
  type WindowsScreen,
} from '@/services/backend';
import { Filter } from './Filters';
import { CATEGORIES, SORTS, TOPICS } from './options';
import { ScreenButton } from './ScreenButton';
import type { Target } from './target';
import { useSearch } from './useSearch';
import { SearchEnd, WallpaperCard, WallpaperGrid } from './WallpaperGrid';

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

export function PictureSearch({
  target,
  text,
  onClear,
}: {
  target: Target;
  text: string;
  onClear: () => void;
}) {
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
      <div className="mb-4 flex flex-wrap gap-2.5">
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
      <WallpaperGrid>
        {items.map(({ id, preview, resolution }) => (
          <WallpaperCard
            key={id}
            preview={preview}
            icon={Image}
            title={resolution.replace('x', ' × ')}
            detail={`wallhaven.cc/w/${id}`}
            busy={saving === id && 'Downloading…'}
          >
            <ScreenButton
              screen="Desktop"
              disabled={busy || profile === null}
              onClick={() => void save(id, 'desktop')}
            />
            <ScreenButton
              screen="Lock screen"
              disabled={busy || profile === null}
              onClick={() => void save(id, 'lock')}
            />
            <span className="flex-1" />
            <Button
              size="icon-sm"
              variant="outline"
              aria-label={id in saved ? 'Saved' : 'Save to My wallpapers'}
              title={id in saved ? 'Saved' : 'Save to My wallpapers'}
              disabled={busy || id in saved}
              onClick={() => void save(id, null)}
            >
              {id in saved ? <Check /> : <Download />}
            </Button>
          </WallpaperCard>
        ))}
      </WallpaperGrid>
      <SearchEnd
        {...rest}
        site="wallhaven.cc"
        text={text}
        note="Your own wallpapers still work."
        count={items.length}
        onMore={loadMore}
        onClear={text ? onClear : undefined}
      />
      <p className="small muted mt-6 text-center">
        Everything you save or set is added to My wallpapers.
      </p>
    </>
  );
}
