import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Choice } from '@/components/ui/choice';
import { ColorButton } from '@/components/ui/color-button';
import { Slider } from '@/components/ui/slider';
import { Switch } from '@/components/ui/switch';
import {
  applyProfileSmooth,
  getSmoothLook,
  setProfileSmooth,
  type SmoothLook,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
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
    <section className="card mt-4 p-5">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <h2 className="h2">Smooth taskbar</h2>
        <span className="flex items-center gap-3">
          Change with this theme
          <Switch
            label="Change Smooth with this theme"
            checked={look !== null}
            onChange={(on) => change(on ? current : null)}
          />
        </span>
      </div>

      {look && (
        <>
          <div className="mt-5 grid gap-6 md:grid-cols-2">
            <Choice
              legend="Theme"
              options={THEMES}
              value={look.theme}
              onChange={(theme) => edit({ theme })}
            />
            <div className="flex flex-wrap items-end gap-3">
              <Choice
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
                <ColorButton
                  label="Accent color of Smooth"
                  className="w-37"
                  value={look.accent.color}
                  onChange={(color) =>
                    edit({ accent: { type: 'color', color } })
                  }
                />
              )}
            </div>
            <Choice
              legend="Seen through panels"
              options={GLASS}
              value={look.glass}
              onChange={(glass) => edit({ glass })}
            />
            {look.glass !== 'solid' && (
              <Slider
                label="Panel transparency"
                min={MIN_TRANSPARENCY}
                max={MAX_TRANSPARENCY}
                value={100 - look.tint}
                onChange={(value) => edit({ tint: 100 - value })}
              />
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
