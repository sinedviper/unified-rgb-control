import { Check } from 'lucide-react';
import { useId, useState } from 'react';
import { t, tName } from '@/i18n';
import { EffectLamps } from '@/features/lamps/Lamps';
import type { EffectInfo, Rgb } from '@/services/backend';

/** Offers a fixed color and the effects that every target has. */
export function EffectPicker({
  infos,
  value,
  color,
  speed,
  onChange,
}: {
  /** The effects of all targets, with repetitions. */
  infos: EffectInfo[];
  /** Null for a fixed color, undefined if none is chosen. */
  value: string | null | undefined;
  color: Rgb;
  speed: number;
  onChange: (effect: string | null) => void;
}) {
  const group = useId();
  const names = new Map(infos.map((info) => [info.effect, tName(info.name)]));

  return (
    <fieldset className="fxs">
      <legend className="sr-only">{t('Effect')}</legend>
      {[[null, t('Static')] as const, ...names].map(([effect, name]) => (
        <EffectTile
          key={effect ?? ''}
          group={group}
          effect={effect}
          name={name}
          color={color}
          speed={speed}
          checked={value === effect}
          onSelect={() => onChange(effect)}
        />
      ))}
    </fieldset>
  );
}

/** Stands still until it is pointed at or reached with the keyboard. */
function EffectTile({
  group,
  effect,
  name,
  color,
  speed,
  checked,
  onSelect,
}: {
  group: string;
  effect: string | null;
  name: string;
  color: Rgb;
  speed: number;
  checked: boolean;
  onSelect: () => void;
}) {
  const [pointed, setPointed] = useState(false);
  const [focused, setFocused] = useState(false);
  return (
    <label
      className="fxt"
      title={name}
      onPointerEnter={() => setPointed(true)}
      onPointerLeave={() => setPointed(false)}
    >
      <input
        type="radio"
        name={group}
        className="sr-only"
        checked={checked}
        onChange={onSelect}
        onFocus={(event) => setFocused(event.target.matches(':focus-visible'))}
        onBlur={() => setFocused(false)}
      />
      <EffectLamps
        effect={effect ?? 'static'}
        color={color}
        speed={speed}
        columns={15}
        rows={4}
        play={effect !== null && (pointed || focused)}
      />
      <span className="name">
        <span className="truncate">{name}</span>
        {checked && <Check className="ic" aria-hidden />}
      </span>
    </label>
  );
}
