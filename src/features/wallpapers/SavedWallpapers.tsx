import { useCallback, useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import {
  addWallpapers,
  deleteWallpaper,
  getEngineWallpapers,
  getSavedWallpapers,
  hideEngineWallpaper,
  openInSteam,
  setEngineWallpaper,
  setSavedWallpaper,
  type EngineWallpaper,
  type SavedWallpaper,
} from '@/services/backend';
import { EngineLockButton } from './EngineLockButton';
import { Filter, SearchField } from './Filters';
import type { Target } from './target';
import { WallpaperCard, WallpaperGrid } from './WallpaperGrid';

const TYPES = [
  { value: '', label: 'All types' },
  { value: 'picture', label: 'Picture' },
  { value: 'video', label: 'Video' },
  { value: 'scene', label: 'Scene' },
  { value: 'web', label: 'Web' },
];

export function SavedWallpapers({ target }: { target: Target }) {
  const [saved, setSaved] = useState<SavedWallpaper[] | null>(null);
  /** Null if Wallpaper Engine is not running, undefined until loaded. */
  const [engine, setEngine] = useState<EngineWallpaper[] | null>();
  const [text, setText] = useState('');
  const [type, setType] = useState('');
  const [showHidden, setShowHidden] = useState(false);
  const [deleting, setDeleting] = useState<string | null>(null);
  const { id, busy, run } = target;

  const loadSaved = useCallback(
    () => getSavedWallpapers().then(setSaved, () => setSaved([])),
    [],
  );

  const loadEngine = useCallback(
    () => getEngineWallpapers().then(setEngine, () => setEngine(null)),
    [],
  );

  // Also after the user has unsubscribed in Steam.
  useEffect(() => {
    void loadSaved();
    void loadEngine();
    const reload = () => void loadEngine();
    window.addEventListener('focus', reload);
    return () => window.removeEventListener('focus', reload);
  }, [loadSaved, loadEngine]);

  async function change(
    action: () => Promise<string[] | void>,
    done: string | null,
  ) {
    await run(action, done);
    await loadSaved();
  }

  const words = text.trim().toLowerCase();
  const matches = (kind: string, title: string) =>
    (!type || type === kind) && title.toLowerCase().includes(words);
  const pictures = (saved ?? []).filter((picture) =>
    matches('picture', pictureTitle(picture)),
  );
  const hidden = (engine ?? []).filter((e) => e.hidden).length;
  const engines = (engine ?? []).filter(
    (e) => (showHidden || !e.hidden) && matches(e.kind, e.title),
  );

  async function hide(file: string, hide: boolean) {
    await run(() => hideEngineWallpaper(file, hide), null);
    await loadEngine();
  }
  const loading = saved === null || engine === undefined;

  return (
    <>
      <div className="mb-5 flex flex-wrap gap-3 text-sm">
        <SearchField
          label="Search my wallpapers"
          value={text}
          onChange={setText}
        />
        <Filter label="Type" options={TYPES} value={type} onChange={setType} />
        {hidden > 0 && (
          <Button
            variant="outline"
            aria-pressed={showHidden}
            onClick={() => setShowHidden(!showHidden)}
          >
            {showHidden ? 'Leave out removed' : `Show removed (${hidden})`}
          </Button>
        )}
        <Button
          disabled={busy}
          onClick={() => void change(addWallpapers, null)}
        >
          Add pictures
        </Button>
      </div>
      <p className="mb-5 text-sm text-muted-foreground">
        Pictures are copied into this app, so you can delete the originals.
        Removing a Wallpaper Engine wallpaper only takes it off this list. To
        delete its files, unsubscribe in Steam.
        {engine === null &&
          ' Wallpaper Engine is not running, so its wallpapers are not listed.'}
      </p>
      <WallpaperGrid>
        {pictures.map((picture) => {
          const { file, preview, width, height, usedBy } = picture;
          return (
            <WallpaperCard
              key={file}
              preview={preview}
              title={pictureTitle(picture)}
              detail={`Picture, ${width} × ${height}`}
            >
              <Button
                size="sm"
                variant="outline"
                disabled={busy || id === null}
                onClick={() =>
                  void change(
                    () => setSavedWallpaper(id!, 'desktop', file),
                    'Desktop',
                  )
                }
              >
                Desktop
              </Button>
              <Button
                size="sm"
                variant="outline"
                disabled={busy || id === null}
                onClick={() =>
                  void change(
                    () => setSavedWallpaper(id!, 'lock', file),
                    'Lock screen',
                  )
                }
              >
                Lock screen
              </Button>
              <Button
                size="sm"
                variant={deleting === file ? 'destructive' : 'ghost'}
                disabled={busy}
                onBlur={() => setDeleting(null)}
                onClick={() => {
                  if (deleting !== file) return setDeleting(file);
                  setDeleting(null);
                  void change(() => deleteWallpaper(file), null);
                }}
              >
                {deleting !== file
                  ? 'Delete'
                  : usedBy.length > 0
                    ? 'Delete from themes too?'
                    : 'Really delete?'}
              </Button>
            </WallpaperCard>
          );
        })}
        {engines.map(({ file, title, preview, kind, workshopId, hidden }) => (
          <WallpaperCard
            key={file}
            preview={preview}
            title={title}
            detail={`Wallpaper Engine, ${kind}`}
          >
            <Button
              size="sm"
              variant="outline"
              disabled={busy || id === null}
              onClick={() =>
                void change(() => setEngineWallpaper(id!, file), 'Desktop')
              }
            >
              Desktop
            </Button>
            <EngineLockButton
              target={target}
              file={file}
              onDone={() => void loadSaved()}
            />
            <Button
              size="sm"
              variant="ghost"
              disabled={busy}
              onClick={() => void hide(file, !hidden)}
            >
              {hidden ? 'Put back' : 'Remove'}
            </Button>
            {workshopId && (
              <Button
                size="sm"
                variant="ghost"
                disabled={busy}
                onClick={() => void run(() => openInSteam(workshopId), null)}
              >
                Unsubscribe in Steam
              </Button>
            )}
          </WallpaperCard>
        ))}
      </WallpaperGrid>
      <p role="status" className="mt-6 text-sm text-muted-foreground">
        {loading
          ? 'Reading your wallpapers…'
          : pictures.length + engines.length === 0
            ? 'No wallpapers here yet.'
            : ''}
      </p>
    </>
  );
}

function pictureTitle({ usedBy }: SavedWallpaper) {
  return usedBy.length > 0 ? `Used by ${usedBy.join(', ')}` : 'Saved picture';
}
