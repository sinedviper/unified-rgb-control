import { cn } from 'cn';
import { Layers } from 'lucide-react';
import { t } from '@/i18n';
import { KIND_ICONS } from '@/features/devices/DeviceCard';
import { RigStrip } from '@/features/lamps/RigLamps';
import { describeLight, type LampState } from '@/features/lamps/rig';
import type { LightOption } from './targets';

function describe({ kind, rig }: LightOption) {
  if (kind === 'all') return undefined;
  const [first, ...rest] = rig[0].lamps.map(({ light }) =>
    describeLight(light),
  );
  return rest.every((text) => text === first) ? first : t('Different zones');
}

/** What to light, each with its present light. */
export function LightTargets({
  options,
  selected,
  states,
  onSelect,
}: {
  options: LightOption[];
  selected: string;
  states: Record<string, LampState>;
  onSelect: (key: string) => void;
}) {
  return (
    <fieldset className="targets">
      <legend className="sr-only">{t('What to light')}</legend>
      {options.map((option) => {
        const Icon =
          option.kind === 'all' ? Layers : KIND_ICONS[option.rig[0].kind];
        const description = describe(option);
        return (
          <label
            key={option.key}
            className={cn('tg', option.kind === 'zone' && 'zone')}
            title={[option.label, description].filter(Boolean).join(': ')}
          >
            <input
              type="radio"
              name="target"
              className="sr-only"
              checked={option.key === selected}
              onChange={() => onSelect(option.key)}
            />
            {option.kind !== 'zone' && <Icon className="ic" aria-hidden />}
            <span className="truncate">{option.label}</span>
            <span className="sr-only">{description}</span>
            <div aria-hidden>
              <RigStrip rig={option.rig} states={states} />
            </div>
          </label>
        );
      })}
    </fieldset>
  );
}
