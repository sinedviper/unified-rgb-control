import { useEffect, useState } from 'react';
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
import { useEngine } from '@/features/wallpapers/useEngine';
import { useSearch } from '@/features/wallpapers/useSearch';
import { SearchEnd } from '@/features/wallpapers/WallpaperGrid';
import {
  downloadProfilePicture,
  getEngineVideos,
  openInSteam,
  searchGifs,
  searchPictures,
  searchWorkshop,
  type DisplaySize,
  type EngineVideo,
  type SearchSort,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';

type Site = 'videos' | 'workshop' | 'wallhaven';

const SITES: { value: Site; label: Text }[] = [
  { value: 'videos', label: 'Videos' },
  { value: 'workshop', label: 'GIFs' },
  { value: 'wallhaven', label: 'Pictures' },
];

const INSTALL_CHECK_MS = 5000;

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
  onVideo,
  onClose,
}: {
  id: number;
  display: DisplaySize;
  onChanged: () => void;
  /** Gets the `id` of an `EngineVideo`, which still has to be converted. */
  onVideo: (video: string) => void;
  onClose: () => void;
}) {
  const { run, problems } = useProfileStore();
  const hasEngine = useEngine();
  const [wanted, setSite] = useState<Site>('videos');
  const site = wanted === 'videos' && !hasEngine ? 'workshop' : wanted;
  const [chosen, setChosen] = useState<string | null>(null);
  const [loading, setLoading] = useState<string | null>(null);

  async function choose(picture: string) {
    if (site === 'videos') return;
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
      title={t('Search videos, GIFs and pictures')}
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
          options={tOptions(
            SITES.filter(({ value }) => hasEngine || value !== 'videos'),
          )}
          value={site}
          onChange={setSite}
        />
      </div>
      {site === 'videos' ? (
        <VideoResults display={display} onVideo={onVideo} />
      ) : (
        <Results
          display={display}
          chosen={chosen}
          loading={loading}
          onChoose={(picture) => void choose(picture)}
        />
      )}
    </Dialog>
  );
}

/** Videos of Wallpaper Engine in full quality, and where to get more. */
function VideoResults({
  display,
  onVideo,
}: {
  display: DisplaySize;
  onVideo: (video: string) => void;
}) {
  const [installed, setInstalled] = useState<EngineVideo[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** Opened in Steam to subscribe. */
  const [opened, setOpened] = useState<string[]>([]);
  const [text, setText] = useState('');
  const [genre, setGenre] = useState('');
  const [sort, setSort] = useState<SearchSort>('best');
  const { items, loadMore, ...rest } = useSearch(
    { text, tags: ['Video', ...(genre ? [genre] : [])], sort },
    searchWorkshop,
  );

  const waiting = opened.some(
    (id) => !installed?.some(({ workshopId }) => workshopId === id),
  );
  useEffect(() => {
    const check = () =>
      getEngineVideos().then(setInstalled, (reason: unknown) =>
        setError(String(reason)),
      );
    void check();
    if (!waiting) return;
    const timer = window.setInterval(() => void check(), INSTALL_CHECK_MS);
    return () => window.clearInterval(timer);
  }, [waiting]);

  const own = new Set(installed?.map(({ workshopId }) => workshopId));
  return (
    <>
      {error && <Problems problems={[error]} />}
      <h3 className="lab">{t('On this PC')}</h3>
      {installed?.length === 0 && (
        <p className="small muted">
          {t('No video wallpapers yet. Get some below.')}
        </p>
      )}
      <Results
        display={display}
        chosen={null}
        loading={null}
        items={installed ?? []}
        onChoose={onVideo}
      />
      <h3 className="lab">{t('More in the Steam Workshop')}</h3>
      <div className="flex flex-wrap gap-3">
        <SearchField
          label={t('Search videos')}
          value={text}
          onChange={setText}
        />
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
          'Choose a video and subscribe to it in Steam. When Steam has downloaded it, it appears above in full quality.',
        )}
      </p>
      <Results
        display={display}
        chosen={null}
        loading={null}
        waiting={opened}
        opensSteam
        items={items.filter(({ id }) => !own.has(id))}
        onChoose={(id) => {
          setOpened((before) => [...before, id]);
          openInSteam(id).catch((reason: unknown) => setError(String(reason)));
        }}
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
          'Small animated previews from the Steam Workshop, at most 256 pixels wide. They look soft on the display. Videos and pictures are sharp.',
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
  waiting = [],
  opensSteam = false,
  onChoose,
}: Props & {
  /** Opened in Steam, but not downloaded yet. */
  waiting?: string[];
  opensSteam?: boolean;
  items: { id: string; title: string; preview: string | null }[];
}) {
  return (
    <ul className="grid grid-cols-3 gap-3 sm:grid-cols-4">
      {items.map(({ id, title, preview }) => (
        <li key={id}>
          <button
            type="button"
            title={title}
            aria-label={
              opensSteam
                ? t('Get in Steam: {title}', { title })
                : t('Show on the display: {title}', { title })
            }
            aria-pressed={id === chosen}
            disabled={loading !== null}
            onClick={() => onChoose(id)}
            className="relative block w-full overflow-hidden rounded-md border transition-colors hover:border-ring aria-pressed:border-foreground aria-pressed:ring-1 aria-pressed:ring-foreground"
          >
            <img
              src={preview ?? undefined}
              alt=""
              loading="lazy"
              style={{ aspectRatio: display.width / display.height }}
              className="w-full bg-well object-cover"
            />
            {waiting.includes(id) && (
              <span className="absolute inset-x-0 bottom-0 bg-popover/80 py-1 text-xs">
                {t('Waiting for Steam…')}
              </span>
            )}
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
