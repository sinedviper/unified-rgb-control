import { Plus, X } from 'lucide-react';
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

  function remove(index: number) {
    const next = levels.filter((_, i) => i !== index);
    const moved = index < level ? level - 1 : level;
    onChange({ levels: next, level: Math.min(moved, next.length - 1) });
  }

  return (
    <section className="card p-5">
      <div className="flex items-baseline justify-between gap-4">
        <h2 className="h2">DPI</h2>
        <p className="text-muted-foreground tabular-nums">Now {view.dpi}</p>
      </div>
      <p className="mt-1 text-muted-foreground">
        From {view.minDpi} to {view.maxDpi}. Select a level to use it, or go
        through them with a button of the mouse.
      </p>
      <ul className="mt-4 flex flex-wrap gap-3">
        {levels.map((dpi, index) => (
          <li
            key={index}
            className="flex items-center gap-2 rounded-md border px-3 py-1.5 has-[input[type=radio]:checked]:border-input has-[input[type=radio]:checked]:bg-selected"
          >
            <input
              type="radio"
              name="dpi-level"
              aria-label={`Use ${dpi} DPI`}
              className="size-4 accent-primary-line"
              checked={index === level}
              onChange={() => onChange({ level: index })}
            />
            <NumberField
              className="w-18"
              key={dpi}
              label={`DPI of level ${index + 1}`}
              value={dpi}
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
              size="icon-xs"
              variant="ghost"
              aria-label={`Remove level ${index + 1}`}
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
              variant="outline"
              onClick={() =>
                onChange({ levels: [...levels, limit(levels.at(-1)! * 2)] })
              }
            >
              <Plus />
              Add level
            </Button>
          </li>
        )}
      </ul>
    </section>
  );
}
