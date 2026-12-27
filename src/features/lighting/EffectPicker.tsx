import { Choice } from '@/features/windows/Choice';
import type { EffectInfo } from '@/services/backend';

/** Offers a fixed color and the effects that every target has. */
export function EffectPicker({
  infos,
  value,
  isShared,
  drawn,
  onChange,
}: {
  /** The effects of all targets, with repetitions. */
  infos: EffectInfo[];
  /** Null for a fixed color. */
  value: string | null;
  /** Whether there are several targets. */
  isShared: boolean;
  /** Names of the targets that need this app to show the effect. */
  drawn: string[];
  onChange: (effect: string | null) => void;
}) {
  const names = new Map(infos.map((info) => [info.effect, info.name]));

  return (
    <div className="text-sm">
      <Choice
        name="effect"
        legend="Effect"
        options={[
          { value: null, label: 'Static' },
          ...[...names].map(([effect, name]) => ({
            value: effect,
            label: name,
          })),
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
      {isShared && (
        <p className="mt-3 text-muted-foreground">
          These work on all of your devices. Choose a single device to see the
          rest of its effects.
        </p>
      )}
    </div>
  );
}
