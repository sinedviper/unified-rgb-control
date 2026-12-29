import { FolderOpen, ImageOff } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { t, tOptions, type Text } from '@/i18n';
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
  setEnginePicture,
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
import { useEngine } from '@/features/wallpapers/useEngine';
import { Setting } from './Setting';
import { SmoothSettings } from './SmoothSettings';
import { useDelayed } from './useDelayed';
import {
  PLACES,
  WallpaperDialog,
  type Chosen,
  type Place,
} from './WallpaperDialog';

const FIRST_ACCENT: Rgb = [0, 120, 212];

const MODES: { value: WindowsMode | null; label: Text }[] = [
  { value: null, label: 'Do not change' },
  { value: 'dark', label: 'Dark' },
  { value: 'light', label: 'Light' },
];

const ACCENTS: { value: boolean; label: Text }[] = [
  { value: false, label: 'Do not change' },
  { value: true, label: 'Own color' },
];

const TRANSPARENCY: { value: boolean | null; label: Text }[] = [
  { value: null, label: 'Do not change' },
  { value: true, label: 'On' },
  { value: false, label: 'Off' },
];

/** Needs a `key` per profile. */
export function WindowsEditor({ id, active }: { id: number; active: boolean }) {
  const { run, busy } = useProfileStore();
  const hasEngine = useEngine();
  const [desktop, setDesktop] = useState<Desktop | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [choosing, setChoosing] = useState<Place | null>(null);
  /** Where the picture of a moving wallpaper goes that is being taken. */
  const [takingPicture, setTakingPicture] = useState<WindowsScreen | null>(
    null,
  );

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
          title={t('Could not read the Windows look of this theme')}
          error={error}
          onRetry={() => void load()}
        />
      )
    );
  }

  const disabled = busy !== null;
  const { wallpaper, moving, lockScreen, accent, mode, transparency } = desktop;

  async function change(action: () => Promise<unknown>) {
    saveColorsNow();
    await run(id, async () => {
      await action();
    });
    await load();
  }

  /** Takes a picture of a moving wallpaper. */
  async function changeSlowly(
    screen: WindowsScreen,
    action: () => Promise<unknown>,
  ) {
    setTakingPicture(screen);
    await change(action);
    setTakingPicture(null);
  }

  function choose(place: Place, { type, file }: Chosen) {
    setChoosing(null);
    if (place === 'moving') {
      void change(() => setEngineWallpaper(id, file));
    } else if (type === 'picture') {
      void change(() => setSavedWallpaper(id, place, file));
    } else {
      void changeSlowly(place, () => setEnginePicture(id, place, file));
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
          place={choosing}
          hasEngine={hasEngine}
          onClose={() => setChoosing(null)}
          onChoose={(chosen) => choose(choosing, chosen)}
        />
      )}

      <div className="split">
        <div className="pictures">
          <Picture title={t(PLACES.desktop)} wallpaper={wallpaper}>
            <Button
              variant="outline"
              size="sm"
              disabled={disabled}
              onClick={() => setChoosing('desktop')}
            >
              {t('My wallpapers')}
            </Button>
            <Button variant="outline" size="sm" asChild>
              <Link to={`/wallpapers?theme=${id}&find=pictures`}>
                {t('Find more')}
              </Link>
            </Button>
            <Button
              variant="outline"
              size="icon-sm"
              aria-label={t('Choose a picture file')}
              title={t('Choose a picture file')}
              disabled={disabled}
              onClick={() =>
                void change(() => chooseProfileWallpaper(id, 'desktop'))
              }
            >
              <FolderOpen />
            </Button>
            {hasEngine && moving && (
              <Button
                variant="outline"
                size="sm"
                disabled={disabled}
                onClick={() =>
                  void changeSlowly('desktop', () =>
                    setEnginePicture(id, 'desktop', moving.file),
                  )
                }
              >
                {t('Same as moving wallpaper')}
              </Button>
            )}
            {wallpaper && (
              <Button
                variant="ghost"
                size="sm"
                disabled={disabled}
                onClick={() =>
                  void change(() => removeProfileWallpaper(id, 'desktop'))
                }
              >
                {t('Do not change')}
              </Button>
            )}
            {moving && !wallpaper && (
              <p className="small muted w-full">
                {t(
                  'Choose a picture too. It is seen whenever Wallpaper Engine does not run.',
                )}
              </p>
            )}
            {takingPicture === 'desktop' && <TakingPicture />}
          </Picture>

          {/* A theme that has one can still get rid of it. */}
          {(hasEngine || moving) && (
            <Picture
              title={t(PLACES.moving)}
              wallpaper={moving}
              empty={wallpaper ? t('Only the picture is shown') : undefined}
            >
              {hasEngine && (
                <>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={disabled}
                    onClick={() => setChoosing('moving')}
                  >
                    {t('My wallpapers')}
                  </Button>
                  <Button variant="outline" size="sm" asChild>
                    <Link to={`/wallpapers?theme=${id}&find=workshop`}>
                      {t('Find more')}
                    </Link>
                  </Button>
                </>
              )}
              {moving && (
                <Button
                  variant="ghost"
                  size="sm"
                  disabled={disabled}
                  onClick={() =>
                    void change(() => setEngineWallpaper(id, null))
                  }
                >
                  {t('Remove')}
                </Button>
              )}
              {moving?.volume != null && (
                <div className="mt-2 w-full">
                  <Slider
                    label={t('Sound')}
                    value={moving.volume}
                    valueText={moving.volume === 0 ? t('Off') : undefined}
                    onChange={(volume) => {
                      setDesktop({
                        ...desktop,
                        moving: { ...moving, volume },
                      });
                      saveVolume(volume);
                    }}
                  />
                </div>
              )}
            </Picture>
          )}

          <Picture title={t('Lock screen')} wallpaper={lockScreen}>
            <Button
              variant="outline"
              size="sm"
              disabled={disabled}
              onClick={() => setChoosing('lock')}
            >
              {t('My wallpapers')}
            </Button>
            <Button variant="outline" size="sm" asChild>
              <Link to={`/wallpapers?theme=${id}&find=pictures`}>
                {t('Find more')}
              </Link>
            </Button>
            <Button
              variant="outline"
              size="icon-sm"
              aria-label={t('Choose a picture file')}
              title={t('Choose a picture file')}
              disabled={disabled}
              onClick={() =>
                void change(() => chooseProfileWallpaper(id, 'lock'))
              }
            >
              <FolderOpen />
            </Button>
            {(wallpaper ?? moving) && (
              <Button
                variant="outline"
                size="sm"
                disabled={disabled}
                onClick={() =>
                  void (wallpaper
                    ? change(() => copyWallpaperToLockScreen(id))
                    : changeSlowly('lock', () => copyWallpaperToLockScreen(id)))
                }
              >
                {t('Same as desktop')}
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
                {t('Do not change')}
              </Button>
            )}
            {takingPicture === 'lock' && <TakingPicture />}
          </Picture>
        </div>

        <div className="flex flex-col gap-4">
          <section className="card rows" aria-label={t('Windows look')}>
            <Setting label={t('Windows mode')}>
              <Choice
                legend={t('Windows mode')}
                hideLegend
                options={tOptions(MODES)}
                value={mode}
                onChange={(value) => changeColors({ mode: value })}
              />
            </Setting>
            <Setting label={t('Accent color')}>
              <Choice
                legend={t('Accent color')}
                hideLegend
                options={tOptions(ACCENTS)}
                value={accent !== null}
                onChange={(own) =>
                  changeColors({ accent: own ? FIRST_ACCENT : null })
                }
              />
              {accent && (
                <ColorButton
                  label={t('Accent color')}
                  className="w-37"
                  value={accent}
                  onChange={(next) => changeColors({ accent: next })}
                />
              )}
            </Setting>
            <Setting label={t('Transparency')}>
              <Choice
                legend={t('Transparency')}
                hideLegend
                options={tOptions(TRANSPARENCY)}
                value={transparency}
                onChange={(value) => changeColors({ transparency: value })}
              />
            </Setting>
          </section>

          <SmoothSettings
            id={id}
            active={active}
            saved={desktop.smooth}
            accent={accent}
          />

          <p className="small muted">
            {t(
              'Anything set to “Do not change” stays the way the previous theme left it.',
            )}
          </p>
          <p className="small muted">
            {t(
              'Google Chrome can take on the accent color too: open a new tab, press “Customize Chrome” and turn on “Follow device colors”.',
            )}
          </p>
        </div>
      </div>
    </>
  );
}

function TakingPicture() {
  return (
    <p role="status" className="muted w-full">
      {t('Taking a picture of the wallpaper…')}
    </p>
  );
}

function Picture({
  title,
  wallpaper,
  empty = t('Not changed by this theme'),
  children,
}: {
  title: string;
  wallpaper: Wallpaper | null;
  /** Shown without a wallpaper. */
  empty?: string;
  children: React.ReactNode;
}) {
  return (
    <section className="card overflow-hidden">
      <div className="flex aspect-video items-center justify-center bg-well">
        {wallpaper?.preview ? (
          <img
            src={wallpaper.preview}
            alt={t('{title} of this theme', { title })}
            className="size-full object-cover"
          />
        ) : (
          <p className="flex flex-col items-center gap-2 text-sm text-muted-foreground">
            <ImageOff className="size-6" strokeWidth={1.5} aria-hidden />
            {wallpaper ? t('No preview') : empty}
          </p>
        )}
      </div>
      <div className="px-3.5 pt-3 pb-3.5">
        <div className="flex items-center gap-3">
          <h2 className="lab flex-1 whitespace-nowrap">{title}</h2>
          {wallpaper?.engineTitle && (
            <span
              className="small muted truncate"
              title={t('Wallpaper Engine: {title}', {
                title: wallpaper.engineTitle,
              })}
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
