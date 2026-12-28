import { useState } from 'react';
import { t, tOptions, type Text } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Choice } from '@/components/ui/choice';
import { Dialog } from '@/components/ui/dialog';
import { Problems } from '@/components/ui/message';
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

type Site = 'workshop' | 'wallhaven';

const SITES: { value: Site; label: Text }[] = [
  { value: 'workshop', label: 'GIFs' },
  { value: 'wallhaven', label: 'Pictures' },
];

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
  onClose,
}: {
  id: number;
  display: DisplaySize;
  onChanged: () => void;
  onClose: () => void;
}) {
  const { run, problems } = useProfileStore();
  const [site, setSite] = useState<Site>('workshop');
  const [chosen, setChosen] = useState<string | null>(null);
  const [loading, setLoading] = useState<string | null>(null);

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
    <Dialog
      title={t('Search GIFs and pictures')}
      width={860}
      onClose={onClose}
      footer={
        <Button variant="outline" onClick={onClose}>
          {t('Close')}
        </Button>
      }
    >
      <Problems problems={problems} />
      <div>
        <Choice
          legend={t('Kind')}
          hideLegend
          options={tOptions(SITES)}
          value={site}
          onChange={setSite}
        />
      </div>
      <Results
        display={display}
        chosen={chosen}
        loading={loading}
        onChoose={(picture) => void choose(picture)}
      />
    </Dialog>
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
      <div className="flex flex-wrap gap-3">
        <SearchField label={t('Search GIFs')} value={text} onChange={setText} />
        <Filter
          label={t('Genre')}
          options={GENRES}
          value={genre}
          onChange={setGenre}
        />
        <Filter
          label={t('Sort by')}
          options={SORTS}
          value={sort}
          onChange={(value) => setSort(value as SearchSort)}
        />
      </div>
      <p className="small muted">
        {t(
          'Small animated previews from the Steam Workshop. They are enlarged to fill the display, so they look softer than pictures.',
        )}
      </p>
      <Results
        {...props}
        items={items.map(({ id, title, preview }) => ({ id, title, preview }))}
      />
      <SearchEnd
        {...rest}
        site={t('The Steam Workshop')}
        text={text}
        count={items.length}
        onMore={loadMore}
        onClear={text ? () => setText('') : undefined}
      />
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
      <div className="flex flex-wrap gap-3">
        <SearchField
          label={t('Search pictures')}
          value={text}
          onChange={setText}
        />
        <Filter
          label={t('Category')}
          options={CATEGORIES}
          value={category}
          onChange={setCategory}
        />
        <Filter
          label={t('Topic')}
          options={TOPICS}
          value={topic}
          onChange={setTopic}
        />
        <Filter
          label={t('Sort by')}
          options={SORTS}
          value={sort}
          onChange={(value) => setSort(value as SearchSort)}
        />
      </div>
      <p className="small muted">
        {t('Pictures from wallhaven.cc. English words find the most.')}
      </p>
      <Results
        {...props}
        items={items.map(({ id, preview, resolution }) => ({
          id,
          title: t('Picture {id}, {resolution}', { id, resolution }),
          preview,
        }))}
      />
      <SearchEnd
        {...rest}
        site="wallhaven.cc"
        text={text}
        count={items.length}
        onMore={loadMore}
        onClear={text ? () => setText('') : undefined}
      />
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
    <ul className="grid grid-cols-3 gap-3 sm:grid-cols-4">
      {items.map(({ id, title, preview }) => (
        <li key={id}>
          <button
            type="button"
            title={title}
            aria-label={t('Show on the display: {title}', { title })}
            aria-pressed={id === chosen}
            disabled={loading !== null}
            onClick={() => onChoose(id)}
            className="relative block w-full overflow-hidden rounded-md border transition-colors hover:border-ring aria-pressed:border-foreground aria-pressed:ring-1 aria-pressed:ring-foreground"
          >
            <img
              src={preview ?? ''}
              alt=""
              loading="lazy"
              style={{ aspectRatio: display.width / display.height }}
              className="w-full bg-well object-cover"
            />
            {(id === loading || id === chosen) && (
              <span className="absolute inset-x-0 bottom-0 bg-popover/80 py-1 text-xs">
                {id === loading ? t('Downloading…') : t('Chosen')}
              </span>
            )}
          </button>
        </li>
      ))}
    </ul>
  );
}
