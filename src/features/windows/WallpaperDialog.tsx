import { useEffect, useState } from 'react';
import { errorText, t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import {
  getEngineWallpapers,
  getSavedWallpapers,
  type EngineWallpaper,
  type SavedWallpaper,
  type WindowsScreen,
} from '@/services/backend';

export type Chosen = { type: 'picture' | 'engine'; file: string };

interface Found {
  pictures: SavedWallpaper[];
  /** Null if Wallpaper Engine is not running. */
  engine: EngineWallpaper[] | null;
}

/** Lets the user pick one of the wallpapers they already have. */
export function WallpaperDialog({
  screen,
  onClose,
  onChoose,
}: {
  screen: WindowsScreen;
  onClose: () => void;
  onChoose: (chosen: Chosen) => void;
}) {
  const [found, setFound] = useState<Found | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let ignore = false;
    Promise.all([getSavedWallpapers(), getEngineWallpapers()]).then(
      ([pictures, engine]) =>
        !ignore &&
        setFound({
          pictures,
          engine: engine?.filter((w) => !w.hidden) ?? null,
        }),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, []);

  const count = found && found.pictures.length + (found.engine?.length ?? 0);
  return (
    <Dialog
      title={screen === 'lock' ? t('Lock screen') : t('Desktop')}
      width={832}
      onClose={onClose}
      footer={
        <Button data-first variant="outline" onClick={onClose}>
          {t('Cancel')}
        </Button>
      }
    >
      <p className="muted" role="status">
        {(error && errorText(error)) ??
          (found === null
            ? t('Reading your wallpapers…')
            : [
                count === 0 && t('You have no wallpapers yet.'),
                found.engine === null
                  ? t(
                      'Wallpaper Engine is not running. Start it and open this list again to see its wallpapers.',
                    )
                  : screen === 'lock'
                    ? t(
                        'The lock screen cannot move, so Wallpaper Engine wallpapers become a still picture. That takes some seconds.',
                      )
                    : t(
                        'Wallpaper Engine has to be running when the theme is applied.',
                      ),
              ]
                .filter(Boolean)
                .join(' '))}
      </p>
      {found && (
        <ul className="grid max-h-[55vh] grid-cols-2 gap-3 overflow-y-auto p-1 sm:grid-cols-3">
          {found.pictures.map(({ file, preview, width, height }) => (
            <Item
              key={file}
              preview={preview}
              title={t('Picture, {width} × {height}', { width, height })}
              onClick={() => onChoose({ type: 'picture', file })}
            />
          ))}
          {found.engine?.map(({ file, title, preview }) => (
            <Item
              key={file}
              preview={preview}
              title={title}
              onClick={() => onChoose({ type: 'engine', file })}
            />
          ))}
        </ul>
      )}
    </Dialog>
  );
}

function Item({
  preview,
  title,
  onClick,
}: {
  preview: string | null;
  title: string;
  onClick: () => void;
}) {
  return (
    <li>
      <button
        type="button"
        onClick={onClick}
        className="w-full overflow-hidden rounded-md border text-left transition-colors hover:border-foreground"
      >
        {preview ? (
          <img
            src={preview}
            alt=""
            className="aspect-video w-full object-cover"
          />
        ) : (
          <span className="block aspect-video bg-well" />
        )}
        <span className="block truncate px-2.5 py-2" title={title}>
          {title}
        </span>
      </button>
    </li>
  );
}
