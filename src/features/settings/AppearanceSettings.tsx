import { useEffect, useState } from 'react';
import { t, tOptions, type Text } from '@/i18n';
import { showLook } from '@/components/useWindowLook';
import { LoadError } from '@/components/LoadError';
import { Choice } from '@/components/ui/choice';
import { Problems } from '@/components/ui/message';
import { Slider } from '@/components/ui/slider';
import { useDelayed } from '@/features/windows/useDelayed';
import {
  getWindowLook,
  setGlass,
  type Glass,
  type WindowLook,
} from '@/services/backend';

const MODES: { value: Glass['mode']; label: Text }[] = [
  { value: 'windows', label: 'Same as Windows' },
  { value: 'on', label: 'On' },
  { value: 'off', label: 'Off' },
];

/** Rows of a card. */
export function AppearanceSettings() {
  const [look, setLook] = useState<WindowLook | null>(null);
  const [error, setError] = useState<string | null>(null);

  /** Counts up to read again. */
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let ignore = false;
    getWindowLook().then(
      (loaded) => !ignore && setLook(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, [attempt]);

  async function save(glass: Glass) {
    setError(null);
    try {
      await setGlass(glass);
      const saved = await getWindowLook();
      setLook(saved);
      showLook(saved);
    } catch (reason) {
      setError(String(reason));
    }
  }
  const [saveLater, saveNow] = useDelayed((glass: Glass) => void save(glass));

  if (!look) {
    return (
      error && (
        <LoadError
          title={t('Could not read the look of the window')}
          error={error}
          className="m-3"
          onRetry={() => {
            setError(null);
            setAttempt(attempt + 1);
          }}
        />
      )
    );
  }
  const { glass, transparency, windowsTransparency } = look;

  function changeStrength(strength: number) {
    if (!look) return;
    const next = { ...look, glass: { ...glass, strength } };
    setLook(next);
    showLook(next);
    saveLater(next.glass);
  }

  return (
    <>
      <div className="row flex-wrap">
        <span className="lab flex-1" aria-hidden>
          {t('Transparent window')}
        </span>
        <Choice
          legend={t('Transparent window')}
          hideLegend
          options={tOptions(MODES)}
          value={glass.mode}
          onChange={(mode) => {
            saveNow();
            void save({ ...glass, mode });
          }}
        />
      </div>
      <div className="row flex-col items-stretch gap-1">
        <Slider
          label={t('Transparency')}
          value={glass.strength}
          disabled={!transparency}
          onChange={changeStrength}
        />
        <p className="small muted">
          {glass.mode !== 'off' && !windowsTransparency
            ? t(
                'Transparency effects are turned off in Windows, so nothing shows through.',
              )
            : glass.strength > 40 && transparency
              ? t(
                  'Text outside the panels can be hard to read over bright windows.',
                )
              : t('The color follows the accent color of Windows.')}
        </p>
        {error && <Problems problems={[error]} />}
      </div>
    </>
  );
}
