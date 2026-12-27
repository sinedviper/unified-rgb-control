import { useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Filter, SearchField } from '@/features/wallpapers/Filters';
import {
  CATEGORIES,
  GENRES,
  SORTS,
  TOPICS,
} from '@/features/wallpapers/options';
import { useSearch } from '@/features/wallpapers/useSearch';
import { SearchEnd } from '@/features/wallpapers/WallpaperGrid';
import {
  downloadProfilePicture,
  searchGifs,
  searchPictures,
  type DisplaySize,
  type SearchSort,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';

interface Props {
  display: DisplaySize;
  /** The picture on the display now, if it was found here. */
  chosen: string | null;
  /** The picture that is being downloaded. */
  loading: string | null;
  onChoose: (picture: string) => void;
}

/** Finds pictures for the display and puts them on it. */
export function DisplaySearch({
  id,
  display,
  onChanged,
}: {
  id: number;
  display: DisplaySize;
  onChanged: () => void;
}) {
  const { run } = useProfileStore();
  const [site, setSite] = useState<'workshop' | 'wallhaven'>('workshop');
  const [chosen, setChosen] = useState<string | null>(null);
  const [loading, setLoading] = useState<string | null>(null);
  const section = useRef<HTMLElement>(null);

  // It opens below the editor, which can fill the window.
  useEffect(() => {
    // Newer browsers return a promise, which React would take for a cleanup.
    void section.current?.scrollIntoView({ block: 'nearest' });
  }, []);

  async function choose(picture: string) {
    setLoading(picture);
    const worked = await run(id, () =>
      downloadProfilePicture(id, site, picture),
    );
    setLoading(null);
    if (!worked) return;
    setChosen(picture);
    onChanged();
  }

  const Results = site === 'workshop' ? GifResults : PictureResults;
  return (
    <section
      ref={section}
      aria-label="Search"
      className="rounded-xl border bg-card p-4 lg:col-span-2"
    >
      <div className="mb-4 flex gap-2" role="group" aria-label="Kind">
        {(['workshop', 'wallhaven'] as const).map((value) => (
          <Button
            key={value}
            size="sm"
            variant={site === value ? 'secondary' : 'ghost'}
            aria-pressed={site === value}
            onClick={() => setSite(value)}
          >
            {value === 'workshop' ? 'GIFs' : 'Pictures'}
          </Button>
        ))}
      </div>
      <Results
        display={display}
        chosen={chosen}
        loading={loading}
        onChoose={(picture) => void choose(picture)}
      />
    </section>
  );
}

function GifResults(props: Props) {
  const [text, setText] = useState('');
  const [genre, setGenre] = useState('');
  const [sort, setSort] = useState<SearchSort>('best');
  const { items, loadMore, ...rest } = useSearch(
    { text, tags: genre ? [genre] : [], sort },
    searchGifs,
  );
  return (
    <>
      <div className="mb-4 flex flex-wrap gap-3 text-sm">
        <SearchField label="Search GIFs" value={text} onChange={setText} />
        <Filter
          label="Genre"
          options={GENRES}
          value={genre}
          onChange={setGenre}
        />
        <Filter
          label="Sort by"
          options={SORTS}
          value={sort}
          onChange={(value) => setSort(value as SearchSort)}
        />
      </div>
      <p className="mb-4 text-sm text-muted-foreground">
        Small animated previews from the Steam Workshop. They are enlarged to
        fill the display, so they look softer than pictures.
      </p>
      <Results
        {...props}
        items={items.map(({ id, title, preview }) => ({ id, title, preview }))}
      />
      <SearchEnd {...rest} count={items.length} onMore={loadMore} />
    </>
  );
}

function PictureResults(props: Props) {
  const [text, setText] = useState('');
  const [category, setCategory] = useState('');
  const [topic, setTopic] = useState('');
  const [sort, setSort] = useState<SearchSort>('best');
  const { items, loadMore, ...rest } = useSearch(
    {
      text,
      category: category || null,
      topic: topic.toLowerCase() || null,
      atLeast: null,
      ratio: null,
      sort,
    },
    searchPictures,
  );
  return (
    <>
      <div className="mb-4 flex flex-wrap gap-3 text-sm">
        <SearchField label="Search pictures" value={text} onChange={setText} />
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
          label="Sort by"
          options={SORTS}
          value={sort}
          onChange={(value) => setSort(value as SearchSort)}
        />
      </div>
      <p className="mb-4 text-sm text-muted-foreground">
        Pictures from wallhaven.cc. English words find the most.
      </p>
      <Results
        {...props}
        items={items.map(({ id, preview, resolution }) => ({
          id,
          title: `Picture ${id}, ${resolution}`,
          preview,
        }))}
      />
      <SearchEnd {...rest} count={items.length} onMore={loadMore} />
    </>
  );
}

function Results({
  items,
  display,
  chosen,
  loading,
  onChoose,
}: Props & {
  items: { id: string; title: string; preview: string | null }[];
}) {
  return (
    <ul className="grid grid-cols-3 gap-3 lg:grid-cols-4">
      {items.map(({ id, title, preview }) => (
        <li key={id}>
          <button
            type="button"
            title={title}
            aria-label={`Show on the display: ${title}`}
            aria-pressed={id === chosen}
            disabled={loading !== null}
            onClick={() => onChoose(id)}
            className="relative block w-full cursor-pointer overflow-hidden rounded-md border transition-colors outline-none hover:border-ring focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-default aria-pressed:border-primary aria-pressed:ring-1 aria-pressed:ring-primary"
          >
            <img
              src={preview ?? ''}
              alt=""
              loading="lazy"
              style={{ aspectRatio: display.width / display.height }}
              className="w-full bg-background object-cover"
            />
            {(id === loading || id === chosen) && (
              <span className="absolute inset-x-0 bottom-0 bg-background/80 py-1 text-xs">
                {id === loading ? 'Downloading…' : 'Chosen'}
              </span>
            )}
          </button>
        </li>
      ))}
    </ul>
  );
}
