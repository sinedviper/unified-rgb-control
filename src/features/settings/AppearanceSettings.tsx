import { useEffect, useState } from 'react';
import { showLook } from '@/components/useWindowLook';
import { SliderRow } from '@/features/lighting/SliderRow';
import { Choice } from '@/features/windows/Choice';
import { useDelayed } from '@/features/windows/useDelayed';
import {
  getWindowLook,
  setGlass,
  type Glass,
  type WindowLook,
} from '@/services/backend';

const MODES: { value: Glass['mode']; label: string }[] = [
  { value: 'windows', label: 'Same as Windows' },
  { value: 'on', label: 'On' },
  { value: 'off', label: 'Off' },
];

export function AppearanceSettings() {
  const [look, setLook] = useState<WindowLook | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let ignore = false;
    getWindowLook().then(
      (loaded) => !ignore && setLook(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, []);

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
    return error && <p className="mt-6 text-sm text-destructive">{error}</p>;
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
    <section className="mt-6 space-y-5 rounded-xl border bg-card px-5 py-4 text-sm">
      <Choice
        name="glass"
        legend="Transparent window"
        options={MODES}
        value={glass.mode}
        onChange={(mode) => {
          saveNow();
          void save({ ...glass, mode });
        }}
      />
      {transparency && (
        <SliderRow
          label="Transparency"
          value={glass.strength}
          onChange={changeStrength}
        />
      )}
      <p className="text-muted-foreground">
        {glass.mode !== 'off' && !windowsTransparency
          ? 'Transparency effects are turned off in Windows, so nothing shows through.'
          : 'The color follows the accent color of Windows. Above 40%, text can be hard to read over bright windows.'}
      </p>
      {error && (
        <p role="alert" className="text-destructive">
          {error}
        </p>
      )}
    </section>
  );
}
