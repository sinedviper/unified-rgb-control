import { Plus, X } from 'lucide-react';
import type { Rgb } from '@/services/backend';
import {
  DEFAULT_COLORS,
  MAX_COLORS,
  usePaletteStore,
} from '@/stores/paletteStore';
import { parseHex, toHex } from './color';

const focusRing =
  'outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background';

export function Palette({
  current,
  onPick,
}: {
  current: Rgb;
  onPick: (color: Rgb) => void;
}) {
  const { colors, add, remove, reset } = usePaletteStore();
  const currentHex = toHex(current);
  const included = colors.includes(currentHex);
  const full = colors.length >= MAX_COLORS;
  const addLabel = included
    ? 'This color is already in the palette'
    : full
      ? `The palette can have at most ${MAX_COLORS} colors`
      : `Add ${currentHex} to the palette`;
  const changed = colors.join() !== DEFAULT_COLORS.join();

  return (
    <div className="mt-4">
      <ul aria-label="Palette" className="flex flex-wrap gap-3">
        {colors.map((hex) => (
          <li key={hex} className="group relative size-8">
            <button
              type="button"
              title={hex}
              aria-label={`Use ${hex}`}
              onClick={() => {
                const color = parseHex(hex);
                if (color) onPick(color);
              }}
              style={{ backgroundColor: hex }}
              className={`size-8 cursor-pointer rounded-full border border-white/15 ${focusRing}`}
            />
            <button
              type="button"
              title="Remove from palette"
              aria-label={`Remove ${hex} from the palette`}
              onClick={() => remove(hex)}
              className={`absolute -top-1.5 -right-1.5 flex size-4.5 cursor-pointer items-center justify-center rounded-full border bg-background text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100 hover:text-foreground focus-visible:opacity-100 ${focusRing}`}
            >
              <X className="size-3" aria-hidden />
            </button>
          </li>
        ))}
        <li>
          <button
            type="button"
            title={addLabel}
            aria-label={addLabel}
            disabled={included || full}
            onClick={() => add(currentHex)}
            className={`flex size-8 cursor-pointer items-center justify-center rounded-full border border-dashed border-muted-foreground text-muted-foreground transition-colors hover:text-foreground disabled:cursor-default disabled:opacity-40 ${focusRing}`}
          >
            <Plus className="size-4" aria-hidden />
          </button>
        </li>
      </ul>
      <p className="mt-3 text-xs text-muted-foreground">
        Pick a color above and press + to add it. Point at a color to remove it.
        {changed && (
          <>
            {' '}
            <button
              type="button"
              onClick={reset}
              className={`cursor-pointer rounded-sm underline underline-offset-2 hover:text-foreground ${focusRing}`}
            >
              Restore the original palette
            </button>
          </>
        )}
      </p>
    </div>
  );
}
