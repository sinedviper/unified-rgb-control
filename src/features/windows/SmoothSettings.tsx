import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { parseHex, toHex } from '@/features/lighting/color';
import {
  applyProfileSmooth,
  getSmoothLook,
  setProfileSmooth,
  type SmoothLook,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { Choice } from './Choice';
import { useDelayed } from './useDelayed';

const THEMES: { value: SmoothLook['theme']; label: string }[] = [
  { value: 'windows', label: 'Like Windows' },
  { value: 'dark', label: 'Dark' },
  { value: 'light', label: 'Light' },
];

const ACCENTS: { value: SmoothLook['accent']['type']; label: string }[] = [
  { value: 'windows', label: 'Like Windows' },
  { value: 'wallpaper', label: 'From wallpaper' },
  { value: 'color', label: 'Own color' },
];

const GLASS: { value: SmoothLook['glass']; label: string }[] = [
  { value: 'live', label: 'Windows behind' },
  { value: 'wallpaper', label: 'Wallpaper only' },
  { value: 'solid', label: 'Nothing' },
];

/** Smooth itself allows 30 to 95 percent solid. */
const MIN_TRANSPARENCY = 5;
const MAX_TRANSPARENCY = 70;

/** Not shown on PCs without Smooth. */
export function SmoothSettings({
  id,
  active,
  saved,
}: {
  id: number;
  active: boolean;
  saved: SmoothLook | null;
}) {
  const { run, busy } = useProfileStore();
  const [look, setLook] = useState(saved);
  const [current, setCurrent] = useState<SmoothLook | null>(null);
  const [save, saveNow] = useDelayed(
    (next: SmoothLook | null) => void run(id, () => setProfileSmooth(id, next)),
  );

  useEffect(() => {
    let ignore = false;
    getSmoothLook().then(
      (loaded) => !ignore && setCurrent(loaded),
      (reason: unknown) => console.error(reason),
    );
    return () => {
      ignore = true;
    };
  }, []);

  if (!current && !look) return null;

  function change(next: SmoothLook | null) {
    setLook(next);
    save(next);
  }

  function edit(changes: Partial<SmoothLook>) {
    change({ ...look!, ...changes });
  }

  return (
    <section className="mt-6 rounded-xl border bg-card p-5 text-sm">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <h2 className="font-medium">Smooth taskbar</h2>
        <label className="flex cursor-pointer items-center gap-2">
          <input
            type="checkbox"
            className="size-4 accent-primary"
            checked={look !== null}
            onChange={(event) => change(event.target.checked ? current : null)}
          />
          Change with this profile
        </label>
      </div>

      {look && (
        <>
          <div className="mt-5 grid gap-6 md:grid-cols-2">
            <Choice
              name="smooth-theme"
              legend="Theme"
              options={THEMES}
              value={look.theme}
              onChange={(theme) => edit({ theme })}
            />
            <div className="flex items-end gap-3">
              <Choice
                name="smooth-accent"
                legend="Accent color"
                options={ACCENTS}
                value={look.accent.type}
                onChange={(type) =>
                  edit({
                    accent:
                      type === 'color'
                        ? { type, color: [120, 210, 255] }
                        : { type },
                  })
                }
              />
              {look.accent.type === 'color' && (
                <input
                  type="color"
                  aria-label="Accent color of Smooth"
                  value={toHex(look.accent.color)}
                  onChange={(event) => {
                    const color = parseHex(event.target.value);
                    if (color) edit({ accent: { type: 'color', color } });
                  }}
                  className="h-9 w-14 shrink-0 cursor-pointer rounded-md border bg-background p-1"
                />
              )}
            </div>
            <Choice
              name="smooth-glass"
              legend="Seen through panels"
              options={GLASS}
              value={look.glass}
              onChange={(glass) => edit({ glass })}
            />
            {look.glass !== 'solid' && (
              <div>
                <div className="flex justify-between">
                  <label htmlFor="smooth-transparency" className="font-medium">
                    Panel transparency
                  </label>
                  <span className="text-muted-foreground tabular-nums">
                    {100 - look.tint}%
                  </span>
                </div>
                <input
                  id="smooth-transparency"
                  type="range"
                  min={MIN_TRANSPARENCY}
                  max={MAX_TRANSPARENCY}
                  value={100 - look.tint}
                  onChange={(event) =>
                    edit({ tint: 100 - Number(event.target.value) })
                  }
                  className="mt-4 w-full cursor-pointer accent-primary"
                />
              </div>
            )}
          </div>
          <div className="mt-5 flex items-center justify-between gap-4 border-t pt-4 text-muted-foreground">
            <p>
              Smooth restarts for a moment to change its look, so changes wait
              until you apply them.
            </p>
            {active && (
              <Button
                size="sm"
                disabled={busy !== null}
                onClick={() => {
                  saveNow();
                  void run(id, async () => {
                    await setProfileSmooth(id, look);
                    await applyProfileSmooth(id);
                  });
                }}
              >
                Apply to Smooth
              </Button>
            )}
          </div>
        </>
      )}
    </section>
  );
}
