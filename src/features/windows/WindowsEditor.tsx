import { ImageOff } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { Link } from 'react-router';
import { Button } from '@/components/ui/button';
import { parseHex, toHex } from '@/features/lighting/color';
import {
  chooseProfileWallpaper,
  copyWallpaperToLockScreen,
  getProfileDesktop,
  removeProfileWallpaper,
  setEngineWallpaper,
  setProfileWindowsColors,
  type Desktop,
  type Rgb,
  type Wallpaper,
  type WindowsColors,
  type WindowsMode,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { Choice } from './Choice';
import { EngineDialog } from './EngineDialog';
import { SmoothSettings } from './SmoothSettings';
import { useDelayed } from './useDelayed';

const FIRST_ACCENT: Rgb = [0, 120, 212];

const MODES: { value: WindowsMode | null; label: string }[] = [
  { value: null, label: 'Do not change' },
  { value: 'dark', label: 'Dark' },
  { value: 'light', label: 'Light' },
];

const TRANSPARENCY: { value: boolean | null; label: string }[] = [
  { value: null, label: 'Do not change' },
  { value: true, label: 'On' },
  { value: false, label: 'Off' },
];

/** Needs a `key` per profile. */
export function WindowsEditor({ id, active }: { id: number; active: boolean }) {
  const { run, apply, busy } = useProfileStore();
  const [desktop, setDesktop] = useState<Desktop | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [choosingEngine, setChoosingEngine] = useState(false);

  const load = useCallback(async () => {
    try {
      setDesktop(await getProfileDesktop(id));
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

  if (!desktop) return error && <p role="alert">{error}</p>;

  const disabled = busy !== null;
  const { wallpaper, lockScreen, accent, mode, transparency } = desktop;

  async function change(action: () => Promise<unknown>) {
    saveColorsNow();
    await run(id, async () => {
      await action();
    });
    await load();
  }

  function changeColors(changes: Partial<WindowsColors>) {
    const colors = { accent, mode, transparency, ...changes };
    setDesktop({ ...desktop!, ...colors });
    saveColors(colors);
  }

  return (
    <>
      {choosingEngine && (
        <EngineDialog
          onClose={() => setChoosingEngine(false)}
          onChoose={(file) => {
            setChoosingEngine(false);
            void change(() => setEngineWallpaper(id, file));
          }}
        />
      )}

      <div className="grid gap-6 md:grid-cols-2">
        <Picture title="Desktop" wallpaper={wallpaper}>
          <Button
            variant="outline"
            size="sm"
            disabled={disabled}
            onClick={() =>
              void change(() => chooseProfileWallpaper(id, 'desktop'))
            }
          >
            Choose picture
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={disabled}
            onClick={() => setChoosingEngine(true)}
          >
            Wallpaper Engine
          </Button>
          <Button variant="outline" size="sm" asChild>
            <Link to={`/wallpapers?profile=${id}`}>Find more</Link>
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
              Remove
            </Button>
          )}
        </Picture>

        <Picture title="Lock screen" wallpaper={lockScreen}>
          <Button
            variant="outline"
            size="sm"
            disabled={disabled}
            onClick={() =>
              void change(() => chooseProfileWallpaper(id, 'lock'))
            }
          >
            Choose picture
          </Button>
          {wallpaper && wallpaper.engineTitle === null && (
            <Button
              variant="outline"
              size="sm"
              disabled={disabled}
              onClick={() => void change(() => copyWallpaperToLockScreen(id))}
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
              Remove
            </Button>
          )}
        </Picture>
      </div>

      <section className="mt-6 grid gap-6 rounded-xl border bg-card p-5 text-sm md:grid-cols-2">
        <Choice
          name="mode"
          legend="Windows mode"
          options={MODES}
          value={mode}
          onChange={(value) => changeColors({ mode: value })}
        />

        <div>
          <h2 className="font-medium">Accent color</h2>
          <div className="mt-3 flex h-9 items-center gap-4">
            <label className="flex cursor-pointer items-center gap-2">
              <input
                type="checkbox"
                className="size-4 accent-primary"
                checked={accent !== null}
                onChange={(event) =>
                  changeColors({
                    accent: event.target.checked ? FIRST_ACCENT : null,
                  })
                }
              />
              Change with this profile
            </label>
            {accent && (
              <input
                type="color"
                aria-label="Accent color"
                value={toHex(accent)}
                onChange={(event) => {
                  const next = parseHex(event.target.value);
                  if (next) changeColors({ accent: next });
                }}
                className="h-9 w-14 cursor-pointer rounded-md border bg-background p-1"
              />
            )}
          </div>
        </div>

        <Choice
          name="transparency"
          legend="Windows transparency"
          options={TRANSPARENCY}
          value={transparency}
          onChange={(value) => changeColors({ transparency: value })}
        />
        <p className="self-end text-muted-foreground">
          Windows can only turn this on or off. How transparent panels are can
          be set for Smooth.
        </p>
      </section>

      <SmoothSettings id={id} active={active} saved={desktop.smooth} />

      <div className="mt-4 flex items-center justify-between gap-4 text-sm text-muted-foreground">
        {active ? (
          <p>Changes are applied to Windows right away and are saved.</p>
        ) : (
          <>
            <p>Changes are saved. Apply the profile to see them.</p>
            <Button
              size="sm"
              disabled={disabled}
              onClick={() => void apply(id)}
            >
              {busy === id ? 'Working…' : 'Apply'}
            </Button>
          </>
        )}
      </div>
      <p className="mt-2 text-sm text-muted-foreground">
        Whatever a profile does not set stays as the previous profile left it.
      </p>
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
    <section className="overflow-hidden rounded-xl border bg-card">
      <div className="flex aspect-video items-center justify-center bg-background">
        {wallpaper?.preview ? (
          <img
            src={wallpaper.preview}
            alt={`${title} of this profile`}
            className="size-full object-cover"
          />
        ) : (
          <p className="flex flex-col items-center gap-2 text-sm text-muted-foreground">
            <ImageOff className="size-6" strokeWidth={1.5} aria-hidden />
            {wallpaper ? 'No preview' : 'Not changed by this profile'}
          </p>
        )}
      </div>
      <div className="p-4">
        <h2 className="text-sm font-medium">{title}</h2>
        {wallpaper?.engineTitle && (
          <p className="mt-1 truncate text-sm text-muted-foreground">
            Wallpaper Engine: {wallpaper.engineTitle}
          </p>
        )}
        <div className="mt-3 flex flex-wrap gap-2">{children}</div>
      </div>
    </section>
  );
}
