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
import { t, tName } from '@/i18n';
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
  setEnginePicture,
  setEngineWallpaper,
  setSavedWallpaper,
  type Desktop,
  type EngineWallpaper,
  type SavedWallpaper,
  type WindowsScreen,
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
  hasEngine,
  onClear,
  onFind,
}: {
  target: Target;
  text: string;
  /** One of `TYPES`. */
  type: string;
  /** Whether Wallpaper Engine is installed. */
  hasEngine: boolean;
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
    done: WindowsScreen | 'moving' | null,
  ) {
    await run(action, done);
    await Promise.all([loadSaved(), loadDesktop()]);
  }

  function usedOn(file: string) {
    const isDesktop =
      desktop?.wallpaper?.file === file || desktop?.moving?.file === file;
    const isLock = desktop?.lockScreen?.file === file;
    if (isDesktop) return isLock ? t('Desktop and lock screen') : t('Desktop');
    return isLock ? t('Lock screen') : undefined;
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
        title={t('Could not read your wallpapers')}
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
          title={t('Delete this picture?')}
          action={t('Delete picture')}
          busy={busy}
          onConfirm={() => change(() => deleteWallpaper(deleting.file), null)}
          onClose={() => setDeleting(null)}
        >
          {deleting.usedBy.length > 0
            ? t('It is also taken out of {names}. This cannot be undone.', {
                names: deleting.usedBy.join(', '),
              })
            : t('The copy in this app is deleted. This cannot be undone.')}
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
              detail={t('Picture, {width} × {height}', { width, height })}
              used={usedOn(file)}
            >
              <ScreenButton
                screen="desktop"
                disabled={busy || id === null}
                onClick={() =>
                  void change(
                    () => setSavedWallpaper(id!, 'desktop', file),
                    'desktop',
                  )
                }
              />
              <ScreenButton
                screen="lock"
                disabled={busy || id === null}
                onClick={() =>
                  void change(
                    () => setSavedWallpaper(id!, 'lock', file),
                    'lock',
                  )
                }
              />
              <span className="flex-1" />
              <Button
                size="icon-sm"
                variant="outline"
                aria-label={t('Delete this picture')}
                title={t('Delete')}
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
            detail={t('Wallpaper Engine, {kind}', { kind: tName(kind) })}
            used={usedOn(file)}
            busy={working === file && t(TAKING_PICTURE)}
          >
            <ScreenButton
              screen="desktop"
              disabled={busy || id === null}
              onClick={() =>
                void change(() => setEngineWallpaper(id!, file), 'moving')
              }
            />
            <ScreenButton
              screen="lock"
              disabled={busy || id === null}
              onClick={async () => {
                setWorking(file);
                await change(() => setEnginePicture(id!, 'lock', file), 'lock');
                setWorking(null);
              }}
            />
            <span className="flex-1" />
            <Button
              size="icon-sm"
              variant="outline"
              aria-label={
                hidden
                  ? t('Put {title} back', { title })
                  : t('Take {title} off this list', { title })
              }
              title={hidden ? t('Put back') : t('Take off this list')}
              disabled={busy}
              onClick={() => void hide(file, !hidden)}
            >
              {hidden ? <Undo2 /> : <X />}
            </Button>
            {workshopId && (
              <Button
                size="icon-sm"
                variant="outline"
                aria-label={t('Unsubscribe from {title} in Steam', { title })}
                title={t('Unsubscribe in Steam')}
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
              {t('Find pictures')}
            </Button>
          </NothingFound>
        ) : (
          <EmptyState
            icon={Image}
            title={t('No wallpapers yet')}
            action={<Button onClick={onFind}>{t('Find pictures')}</Button>}
          >
            {t('Add pictures from your PC, or look for new ones.')}
          </EmptyState>
        ))}
      <div className="small mt-6 flex flex-col items-center gap-3 text-center">
        {hidden > 0 && (
          <span className="flex items-center gap-3">
            <Switch
              label={t('Show wallpapers taken off this list')}
              checked={showHidden}
              onChange={setShowHidden}
            />
            {t('Show wallpapers taken off this list ({count})', {
              count: hidden,
            })}
          </span>
        )}
        {hasEngine && (
          <p className="muted">
            {engine === null
              ? t(
                  'Wallpaper Engine is not running, so its wallpapers are not listed.',
                )
              : t(
                  'To delete the files of a Wallpaper Engine wallpaper, unsubscribe in Steam.',
                )}
          </p>
        )}
      </div>
    </>
  );
}

function pictureTitle({ usedBy }: SavedWallpaper) {
  return usedBy.length > 0
    ? t('Used by {names}', { names: usedBy.join(', ') })
    : t('Saved picture');
}
