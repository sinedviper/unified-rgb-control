import { FolderOpen, ImageOff } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { LoadError } from '@/components/LoadError';
import { Link } from 'react-router';
import { Button } from '@/components/ui/button';
import { Choice } from '@/components/ui/choice';
import { ColorButton } from '@/components/ui/color-button';
import { Slider } from '@/components/ui/slider';
import {
  chooseProfileWallpaper,
  copyWallpaperToLockScreen,
  getProfileDesktop,
  removeProfileWallpaper,
  setEngineLockScreen,
  setEngineVolume,
  setEngineWallpaper,
  setProfileWindowsColors,
  setSavedWallpaper,
  type Desktop,
  type Rgb,
  type Wallpaper,
  type WindowsColors,
  type WindowsMode,
  type WindowsScreen,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { Setting } from './Setting';
import { SmoothSettings } from './SmoothSettings';
import { useDelayed } from './useDelayed';
import { WallpaperDialog, type Chosen } from './WallpaperDialog';

const FIRST_ACCENT: Rgb = [0, 120, 212];

const MODES: { value: WindowsMode | null; label: string }[] = [
  { value: null, label: 'Do not change' },
  { value: 'dark', label: 'Dark' },
  { value: 'light', label: 'Light' },
];

const ACCENTS = [
  { value: false, label: 'Do not change' },
  { value: true, label: 'Own color' },
];

const TRANSPARENCY: { value: boolean | null; label: string }[] = [
  { value: null, label: 'Do not change' },
  { value: true, label: 'On' },
  { value: false, label: 'Off' },
];

/** Needs a `key` per profile. */
export function WindowsEditor({ id, active }: { id: number; active: boolean }) {
  const { run, busy } = useProfileStore();
  const [desktop, setDesktop] = useState<Desktop | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [choosing, setChoosing] = useState<WindowsScreen | null>(null);
  const [takingPicture, setTakingPicture] = useState(false);

  const load = useCallback(async () => {
    try {
      setDesktop(await getProfileDesktop(id));
      setError(null);
    } catch (reason) {
      setError(String(reason));
    }
  }, [id]);

  useEffect(() => {
    void load();
  }, [load]);

  const [saveColors, saveColorsNow] = useDelayed(
    (colors: WindowsColors) =>
      void run(id, () => setProfileWindowsColors(id, colors)),
  );

  const [saveVolume] = useDelayed(
    (volume: number) => void run(id, () => setEngineVolume(id, volume)),
  );

  if (!desktop) {
    return (
      error && (
        <LoadError
          what="the Windows look of this theme"
          error={error}
          onRetry={() => void load()}
        />
      )
    );
  }

  const disabled = busy !== null;
  const { wallpaper, lockScreen, accent, mode, transparency } = desktop;

  async function change(action: () => Promise<unknown>) {
    saveColorsNow();
    await run(id, async () => {
      await action();
    });
    await load();
  }

  /** Taking a picture for the lock screen is slow. */
  async function changeLock(engine: boolean, action: () => Promise<unknown>) {
    setTakingPicture(engine);
    await change(action);
    setTakingPicture(false);
  }

  function choose(screen: WindowsScreen, { type, file }: Chosen) {
    setChoosing(null);
    if (type === 'picture') {
      void change(() => setSavedWallpaper(id, screen, file));
    } else if (screen === 'desktop') {
      void change(() => setEngineWallpaper(id, file));
    } else {
      void changeLock(true, () => setEngineLockScreen(id, file));
    }
  }

  function changeColors(changes: Partial<WindowsColors>) {
    const colors = { accent, mode, transparency, ...changes };
    setDesktop({ ...desktop!, ...colors });
    saveColors(colors);
  }

  return (
    <>
      {choosing && (
        <WallpaperDialog
          screen={choosing}
          onClose={() => setChoosing(null)}
          onChoose={(chosen) => choose(choosing, chosen)}
        />
      )}

      <div className="split">
        <div className="pictures">
          <Picture title="Desktop" wallpaper={wallpaper}>
            <Button
              variant="outline"
              size="sm"
              disabled={disabled}
              onClick={() => setChoosing('desktop')}
            >
              My wallpapers
            </Button>
            <Button variant="outline" size="sm" asChild>
              <Link to={`/wallpapers?theme=${id}`}>Find more</Link>
            </Button>
            <Button
              variant="outline"
              size="icon-sm"
              aria-label="Choose a picture file"
              title="Choose a picture file"
              disabled={disabled}
              onClick={() =>
                void change(() => chooseProfileWallpaper(id, 'desktop'))
              }
            >
              <FolderOpen />
            </Button>
            {wallpaper && (
              <Button
                variant="ghost"
                size="sm"
                disabled={disabled}
                onClick={() =>
                  void change(() => removeProfileWallpaper(id, 'desktop'))
                }
              >
                Do not change
              </Button>
            )}
            {wallpaper?.volume != null && (
              <div className="mt-2 w-full">
                <Slider
                  label="Sound"
                  value={wallpaper.volume}
                  valueText={wallpaper.volume === 0 ? 'Off' : undefined}
                  onChange={(volume) => {
                    setDesktop({
                      ...desktop,
                      wallpaper: { ...wallpaper, volume },
                    });
                    saveVolume(volume);
                  }}
                />
              </div>
            )}
          </Picture>

          <Picture title="Lock screen" wallpaper={lockScreen}>
            <Button
              variant="outline"
              size="sm"
              disabled={disabled}
              onClick={() => setChoosing('lock')}
            >
              My wallpapers
            </Button>
            <Button variant="outline" size="sm" asChild>
              <Link to={`/wallpapers?theme=${id}&find=pictures`}>
                Find more
              </Link>
            </Button>
            <Button
              variant="outline"
              size="icon-sm"
              aria-label="Choose a picture file"
              title="Choose a picture file"
              disabled={disabled}
              onClick={() =>
                void change(() => chooseProfileWallpaper(id, 'lock'))
              }
            >
              <FolderOpen />
            </Button>
            {wallpaper && (
              <Button
                variant="outline"
                size="sm"
                disabled={disabled}
                onClick={() =>
                  void changeLock(wallpaper.engineTitle !== null, () =>
                    copyWallpaperToLockScreen(id),
                  )
                }
              >
                Same as desktop
              </Button>
            )}
            {lockScreen && (
              <Button
                variant="ghost"
                size="sm"
                disabled={disabled}
                onClick={() =>
                  void change(() => removeProfileWallpaper(id, 'lock'))
                }
              >
                Do not change
              </Button>
            )}
            {takingPicture && (
              <p role="status" className="muted w-full">
                Taking a picture of the wallpaper…
              </p>
            )}
          </Picture>
        </div>

        <div className="flex flex-col gap-4">
          <section className="card rows" aria-label="Windows look">
            <Setting label="Windows mode">
              <Choice
                legend="Windows mode"
                hideLegend
                options={MODES}
                value={mode}
                onChange={(value) => changeColors({ mode: value })}
              />
            </Setting>
            <Setting label="Accent color">
              <Choice
                legend="Accent color"
                hideLegend
                options={ACCENTS}
                value={accent !== null}
                onChange={(own) =>
                  changeColors({ accent: own ? FIRST_ACCENT : null })
                }
              />
              {accent && (
                <ColorButton
                  label="Accent color"
                  className="w-37"
                  value={accent}
                  onChange={(next) => changeColors({ accent: next })}
                />
              )}
            </Setting>
            <Setting label="Transparency">
              <Choice
                legend="Transparency"
                hideLegend
                options={TRANSPARENCY}
                value={transparency}
                onChange={(value) => changeColors({ transparency: value })}
              />
            </Setting>
          </section>

          <SmoothSettings id={id} active={active} saved={desktop.smooth} />

          <p className="small muted">
            Anything set to “Do not change” stays the way the previous theme
            left it.
          </p>
        </div>
      </div>
    </>
  );
}

function Picture({
  title,
  wallpaper,
  children,
}: {
  title: string;
  wallpaper: Wallpaper | null;
  children: React.ReactNode;
}) {
  return (
    <section className="card overflow-hidden">
      <div className="flex aspect-video items-center justify-center bg-well">
        {wallpaper?.preview ? (
          <img
            src={wallpaper.preview}
            alt={`${title} of this theme`}
            className="size-full object-cover"
          />
        ) : (
          <p className="flex flex-col items-center gap-2 text-sm text-muted-foreground">
            <ImageOff className="size-6" strokeWidth={1.5} aria-hidden />
            {wallpaper ? 'No preview' : 'Not changed by this theme'}
          </p>
        )}
      </div>
      <div className="px-3.5 pt-3 pb-3.5">
        <div className="flex items-center gap-3">
          <h2 className="lab flex-1 whitespace-nowrap">{title}</h2>
          {wallpaper?.engineTitle && (
            <span
              className="small muted truncate"
              title={`Wallpaper Engine: ${wallpaper.engineTitle}`}
            >
              {wallpaper.engineTitle}
            </span>
          )}
        </div>
        <div className="mt-2.5 flex flex-wrap gap-1.5">{children}</div>
      </div>
    </section>
  );
}
