import { Check, Plus, X } from 'lucide-react';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { NumberField } from '@/components/ui/field';
import type { MouseSettings, MouseView } from '@/services/backend';
import { MAX_LEVELS } from './actions';

export function DpiLevels({
  view,
  settings,
  onChange,
}: {
  view: MouseView;
  settings: MouseSettings;
  onChange: (changes: Partial<MouseSettings>) => void;
}) {
  const { levels, level } = settings;
  const limit = (dpi: number) =>
    Math.min(view.maxDpi, Math.max(view.minDpi, Math.round(dpi)));

  /** Not known before the mouse has answered for the first time. */
  const hasRange = view.maxDpi > 0;

  function remove(index: number) {
    const next = levels.filter((_, i) => i !== index);
    const moved = index < level ? level - 1 : level;
    onChange({ levels: next, level: Math.min(moved, next.length - 1) });
  }

  return (
    <section className="card flex flex-col gap-3.5 p-4">
      <div className="flex items-center gap-3">
        <h2 className="h2 flex-1">DPI</h2>
        <span className="tn">
          {t('Now {dpi}', { dpi: view.connected ? view.dpi : '–' })}
        </span>
      </div>
      <ul className="flex flex-wrap items-center gap-2.5">
        {levels.map((dpi, index) => (
          <li key={index} className="level">
            <label>
              <input
                type="radio"
                name="dpi-level"
                className="sr-only"
                checked={index === level}
                onChange={() => onChange({ level: index })}
              />
              {index === level ? <Check className="ic" aria-hidden /> : <i />}
              {t('Level {number}', { number: index + 1 })}
            </label>
            <NumberField
              className="w-18"
              key={dpi}
              label={t('DPI of level {number}', { number: index + 1 })}
              value={dpi}
              disabled={!hasRange}
              onChange={(value) =>
                onChange({
                  levels: levels.map((old, i) =>
                    i === index ? limit(value) : old,
                  ),
                  level: index,
                })
              }
            />
            <Button
              size="icon-sm"
              variant="ghost"
              aria-label={t('Remove level {number}', { number: index + 1 })}
              title={t('Remove')}
              disabled={levels.length === 1}
              onClick={() => remove(index)}
            >
              <X />
            </Button>
          </li>
        ))}
        {levels.length < MAX_LEVELS && (
          <li>
            <Button
              variant="ghost"
              disabled={!hasRange}
              onClick={() =>
                onChange({ levels: [...levels, limit(levels.at(-1)! * 2)] })
              }
            >
              <Plus />
              {t('Add level')}
            </Button>
          </li>
        )}
      </ul>
      <p className="small muted">
        {hasRange
          ? t('Up to {max} levels, each from {minDpi} to {maxDpi}.', {
              max: MAX_LEVELS,
              minDpi: view.minDpi,
              maxDpi: view.maxDpi,
            })
          : t('Levels can be changed once the mouse has answered.')}
      </p>
    </section>
  );
}
