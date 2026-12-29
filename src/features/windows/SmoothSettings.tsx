import { useEffect, useState } from 'react';
import { t, tOptions, type Text } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Choice } from '@/components/ui/choice';
import { ColorButton } from '@/components/ui/color-button';
import { CommitLine } from '@/components/ui/commit-line';
import { Slider } from '@/components/ui/slider';
import { Switch } from '@/components/ui/switch';
import {
  applyProfileSmooth,
  getSmoothLook,
  setProfileSmooth,
  type Rgb,
  type SmoothLook,
} from '@/services/backend';
import { mainColor } from '@/features/lamps/rig';
import { useProfileStore } from '@/stores/profileStore';
import { Setting } from './Setting';
import { useDelayed } from './useDelayed';

const FIRST_ACCENT: Rgb = [120, 210, 255];

const THEMES: { value: SmoothLook['theme']; label: Text }[] = [
  { value: 'windows', label: 'Like Windows' },
  { value: 'dark', label: 'Dark' },
  { value: 'light', label: 'Light' },
];

const ACCENTS: { value: SmoothLook['accent']['type']; label: Text }[] = [
  { value: 'windows', label: 'Like Windows' },
  { value: 'wallpaper', label: 'From wallpaper' },
  { value: 'color', label: 'Own color' },
];

const GLASS: { value: SmoothLook['glass']; label: Text }[] = [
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
  accent,
}: {
  id: number;
  active: boolean;
  saved: SmoothLook | null;
  /** That the theme gives Windows. */
  accent: Rgb | null;
}) {
  const { run, busy, data } = useProfileStore();
  const theme = data?.profiles.find((p) => p.id === id);
  const name = theme?.name;
  const color = accent ?? mainColor(theme?.lights ?? []) ?? FIRST_ACCENT;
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

  /** Smooth itself takes the color from the wallpaper unless told otherwise. */
  function withColorOfTheme(now: SmoothLook): SmoothLook {
    if (now.accent.type !== 'wallpaper') return now;
    return {
      ...now,
      accent: accent ? { type: 'windows' } : { type: 'color', color },
    };
  }

  // Smooth keeps its look until it has restarted.
  const waits =
    active && look && JSON.stringify(look) !== JSON.stringify(current);

  return (
    <section className="card rows" aria-label={t('Smooth taskbar')}>
      <div className="row">
        <div className="min-w-0 flex-1">
          <h2 className="lab">{t('Smooth taskbar')}</h2>
          <p className="small muted">
            {t('Changes wait here, because Smooth restarts for a moment.')}
          </p>
        </div>
        <span className="small">{t('Change with this theme')}</span>
        <Switch
          label={t('Change Smooth with this theme')}
          checked={look !== null}
          onChange={(on) =>
            change(on && current ? withColorOfTheme(current) : null)
          }
        />
      </div>

      {look && (
        <>
          <Setting label={t('Theme')}>
            <Choice
              legend={t('Theme of Smooth')}
              hideLegend
              options={tOptions(THEMES)}
              value={look.theme}
              onChange={(theme) => edit({ theme })}
            />
          </Setting>
          <Setting label={t('Accent color')}>
            <Choice
              legend={t('Accent color of Smooth')}
              hideLegend
              options={tOptions(ACCENTS)}
              value={look.accent.type}
              onChange={(type) =>
                edit({
                  accent: type === 'color' ? { type, color } : { type },
                })
              }
            />
            {look.accent.type === 'color' && (
              <ColorButton
                label={t('Accent color of Smooth')}
                className="w-37"
                value={look.accent.color}
                onChange={(color) => edit({ accent: { type: 'color', color } })}
              />
            )}
          </Setting>
          <Setting label={t('Seen through panels')}>
            <Choice
              legend={t('Seen through panels')}
              hideLegend
              options={tOptions(GLASS)}
              value={look.glass}
              onChange={(glass) => edit({ glass })}
            />
          </Setting>
          {look.glass !== 'solid' && (
            <Setting label={t('Panel transparency')}>
              <div className="flex w-full items-center gap-3.5">
                <Slider
                  label={t('Panel transparency')}
                  hideLabel
                  min={MIN_TRANSPARENCY}
                  max={MAX_TRANSPARENCY}
                  value={100 - look.tint}
                  onChange={(value) => edit({ tint: 100 - value })}
                />
                <span className="tn w-10 text-right">{100 - look.tint}%</span>
              </div>
            </Setting>
          )}
          <div className="row">
            <CommitLine
              mode={active ? (waits ? 'wait' : 'saved') : 'file'}
              name={name}
            />
            <span className="flex-1" />
            {active && (
              <Button
                disabled={busy !== null || !waits}
                onClick={() => {
                  saveNow();
                  void run(id, async () => {
                    await setProfileSmooth(id, look);
                    await applyProfileSmooth(id);
                  }).then((worked) => worked && setCurrent(look));
                }}
              >
                {t('Apply to Smooth')}
              </Button>
            )}
          </div>
        </>
      )}
    </section>
  );
}
