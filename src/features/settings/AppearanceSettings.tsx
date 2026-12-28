import { useEffect, useState } from 'react';
import { showLook } from '@/components/useWindowLook';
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
    return error && <Problems problems={[error]} />;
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
    <section className="card space-y-4 p-4">
      <Choice
        legend="Transparent window"
        options={MODES}
        value={glass.mode}
        onChange={(mode) => {
          saveNow();
          void save({ ...glass, mode });
        }}
      />
      {transparency && (
        <Slider
          label="Transparency"
          value={glass.strength}
          onChange={changeStrength}
        />
      )}
      <p className="small muted">
        {glass.mode !== 'off' && !windowsTransparency
          ? 'Transparency effects are turned off in Windows, so nothing shows through.'
          : glass.strength > 40
            ? 'Text outside the panels can be hard to read over bright windows.'
            : 'The color follows the accent color of Windows.'}
      </p>
      {error && <Problems problems={[error]} />}
    </section>
  );
}
