import {
  Box,
  Clapperboard,
  ExternalLink,
  Globe,
  Image,
  Trash2,
  Undo2,
  X,
} from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { EmptyState } from '@/components/EmptyState';
import { LoadError } from '@/components/LoadError';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Switch } from '@/components/ui/switch';
import {
  deleteWallpaper,
  getEngineWallpapers,
  getProfileDesktop,
  getSavedWallpapers,
  hideEngineWallpaper,
  openInSteam,
  setEngineLockScreen,
  setEngineWallpaper,
  setSavedWallpaper,
  type Desktop,
  type EngineWallpaper,
  type SavedWallpaper,
} from '@/services/backend';
import { ScreenButton, TAKING_PICTURE } from './ScreenButton';
import type { Target } from './target';
import {
  LoadingCards,
  NothingFound,
  WallpaperCard,
  WallpaperGrid,
} from './WallpaperGrid';

export const TYPES = [
  { value: '', label: 'All types' },
  { value: 'picture', label: 'Picture' },
  { value: 'video', label: 'Video' },
  { value: 'scene', label: 'Scene' },
  { value: 'web', label: 'Web' },
];

const KIND_ICONS = { video: Clapperboard, scene: Box, web: Globe };

export function SavedWallpapers({
  target,
  text,
  type,
  onClear,
  onFind,
}: {
  target: Target;
  text: string;
  /** One of `TYPES`. */
  type: string;
  onClear: () => void;
  onFind: () => void;
}) {
  const [saved, setSaved] = useState<SavedWallpaper[] | null>(null);
  /** Null if Wallpaper Engine is not running, undefined until loaded. */
  const [engine, setEngine] = useState<EngineWallpaper[] | null>();
  /** What the theme shows now. */
  const [desktop, setDesktop] = useState<Desktop | null>(null);
  /** Gives its picture to the lock screen. */
  const [working, setWorking] = useState<string | null>(null);
  const [showHidden, setShowHidden] = useState(false);
  const [deleting, setDeleting] = useState<SavedWallpaper | null>(null);
  const { id, busy, run } = target;

  const [error, setError] = useState<string | null>(null);

  const loadSaved = useCallback(async () => {
    try {
      setSaved(await getSavedWallpapers());
    } catch (reason) {
      setError(String(reason));
    }
  }, []);

  const loadEngine = useCallback(async () => {
    try {
      setEngine(await getEngineWallpapers());
    } catch (reason) {
      setError(String(reason));
    }
  }, []);

  const loadDesktop = useCallback(async () => {
    setDesktop(id === null ? null : await getProfileDesktop(id));
  }, [id]);
  useEffect(() => {
    loadDesktop().catch((reason: unknown) => console.error(reason));
  }, [loadDesktop]);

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
    await Promise.all([loadSaved(), loadDesktop()]);
  }

  function usedOn(file: string) {
    const isDesktop = desktop?.wallpaper?.file === file;
    const isLock = desktop?.lockScreen?.file === file;
    if (isDesktop) return isLock ? 'Desktop and lock screen' : 'Desktop';
    return isLock ? 'Lock screen' : undefined;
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

  if (error) {
    return (
      <LoadError
        what="your wallpapers"
        error={error}
        onRetry={() => {
          setError(null);
          void loadSaved();
          void loadEngine();
        }}
      />
    );
  }
  if (loading) return <LoadingCards />;

  const isFiltered = words !== '' || type !== '';
  return (
    <>
      {deleting && (
        <ConfirmDialog
          title="Delete this picture?"
          action="Delete picture"
          busy={busy}
          onConfirm={() => change(() => deleteWallpaper(deleting.file), null)}
          onClose={() => setDeleting(null)}
        >
          {deleting.usedBy.length > 0
            ? `It is also taken out of ${deleting.usedBy.join(', ')}. `
            : 'The copy in this app is deleted. '}
          This cannot be undone.
        </ConfirmDialog>
      )}
      <WallpaperGrid>
        {pictures.map((picture) => {
          const { file, preview, width, height } = picture;
          return (
            <WallpaperCard
              key={file}
              preview={preview}
              icon={Image}
              title={pictureTitle(picture)}
              detail={`Picture, ${width} × ${height}`}
              used={usedOn(file)}
            >
              <ScreenButton
                screen="Desktop"
                disabled={busy || id === null}
                onClick={() =>
                  void change(
                    () => setSavedWallpaper(id!, 'desktop', file),
                    'Desktop',
                  )
                }
              />
              <ScreenButton
                screen="Lock screen"
                disabled={busy || id === null}
                onClick={() =>
                  void change(
                    () => setSavedWallpaper(id!, 'lock', file),
                    'Lock screen',
                  )
                }
              />
              <span className="flex-1" />
              <Button
                size="icon-sm"
                variant="outline"
                aria-label="Delete this picture"
                title="Delete"
                disabled={busy}
                onClick={() => setDeleting(picture)}
              >
                <Trash2 />
              </Button>
            </WallpaperCard>
          );
        })}
        {engines.map(({ file, title, preview, kind, workshopId, hidden }) => (
          <WallpaperCard
            key={file}
            preview={preview}
            icon={KIND_ICONS[kind]}
            title={title}
            detail={`Wallpaper Engine, ${kind}`}
            used={usedOn(file)}
            busy={working === file && TAKING_PICTURE}
          >
            <ScreenButton
              screen="Desktop"
              disabled={busy || id === null}
              onClick={() =>
                void change(() => setEngineWallpaper(id!, file), 'Desktop')
              }
            />
            <ScreenButton
              screen="Lock screen"
              disabled={busy || id === null}
              onClick={async () => {
                setWorking(file);
                await change(
                  () => setEngineLockScreen(id!, file),
                  'Lock screen',
                );
                setWorking(null);
              }}
            />
            <span className="flex-1" />
            <Button
              size="icon-sm"
              variant="outline"
              aria-label={
                hidden ? `Put ${title} back` : `Take ${title} off this list`
              }
              title={hidden ? 'Put back' : 'Take off this list'}
              disabled={busy}
              onClick={() => void hide(file, !hidden)}
            >
              {hidden ? <Undo2 /> : <X />}
            </Button>
            {workshopId && (
              <Button
                size="icon-sm"
                variant="outline"
                aria-label={`Unsubscribe from ${title} in Steam`}
                title="Unsubscribe in Steam"
                disabled={busy}
                onClick={() => void run(() => openInSteam(workshopId), null)}
              >
                <ExternalLink />
              </Button>
            )}
          </WallpaperCard>
        ))}
      </WallpaperGrid>
      {pictures.length + engines.length === 0 &&
        (isFiltered ? (
          <NothingFound text={text} onClear={onClear}>
            <Button variant="outline" onClick={onFind}>
              Find pictures
            </Button>
          </NothingFound>
        ) : (
          <EmptyState
            icon={Image}
            title="No wallpapers yet"
            action={<Button onClick={onFind}>Find pictures</Button>}
          >
            Add pictures from your PC, or look for new ones.
          </EmptyState>
        ))}
      <div className="small mt-6 flex flex-col items-center gap-3 text-center">
        {hidden > 0 && (
          <span className="flex items-center gap-3">
            <Switch
              label="Show wallpapers taken off this list"
              checked={showHidden}
              onChange={setShowHidden}
            />
            Show wallpapers taken off this list ({hidden})
          </span>
        )}
        <p className="muted">
          {engine === null
            ? 'Wallpaper Engine is not running, so its wallpapers are not listed.'
            : 'To delete the files of a Wallpaper Engine wallpaper, unsubscribe in Steam.'}
        </p>
      </div>
    </>
  );
}

function pictureTitle({ usedBy }: SavedWallpaper) {
  return usedBy.length > 0 ? `Used by ${usedBy.join(', ')}` : 'Saved picture';
}
