import { Choice } from '@/features/windows/Choice';
import type { EffectInfo } from '@/services/backend';

/** Offers a fixed color and every effect that at least one target has. */
export function EffectPicker({
  infos,
  value,
  without,
  drawn,
  onChange,
}: {
  /** The effects of all targets, with repetitions. */
  infos: EffectInfo[];
  /** Null for a fixed color. */
  value: string | null;
  /** Names of the targets that do not have the chosen effect. */
  without: string[];
  /** Names of the targets that need this app to show the effect. */
  drawn: string[];
  onChange: (effect: string | null) => void;
}) {
  const names = new Map(infos.map((info) => [info.effect, info.name]));
  const count = (effect: string) =>
    infos.filter((info) => info.effect === effect).length;
  // Those that most devices have come first.
  const effects = [...names].sort(([a], [b]) => count(b) - count(a));

  return (
    <div className="text-sm">
      <Choice
        name="effect"
        legend="Effect"
        options={[
          { value: null, label: 'Static' },
          ...effects.map(([effect, name]) => ({ value: effect, label: name })),
        ]}
        value={value}
        onChange={onChange}
      />
      {drawn.length > 0 && (
        <p className="mt-3 text-muted-foreground">
          {drawn.join(', ')} has no effects of its own. This app draws them in
          small steps, so keep it running, for example in the tray.
        </p>
      )}
      {without.length > 0 && (
        <p className="mt-3 text-muted-foreground">
          Not available on {without.join(', ')}. They keep what they show.
        </p>
      )}
    </div>
  );
}
