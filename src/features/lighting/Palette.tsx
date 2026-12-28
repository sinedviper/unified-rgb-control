import { Plus, RotateCcw, X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import type { Rgb } from '@/services/backend';
import {
  DEFAULT_COLORS,
  MAX_COLORS,
  usePaletteStore,
} from '@/stores/paletteStore';
import { parseHex, toHex } from './color';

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

  return (
    <div role="group" aria-label="Palette" className="pal">
      {colors.map((hex) => (
        <span key={hex} className="swx">
          <button
            type="button"
            title={hex}
            aria-label={`Use ${hex}`}
            aria-pressed={hex === currentHex}
            className="sw"
            style={{ background: hex }}
            onClick={() => {
              const color = parseHex(hex);
              if (color) onPick(color);
            }}
          />
          <button
            type="button"
            title="Remove from palette"
            aria-label={`Remove ${hex} from the palette`}
            className="x"
            onClick={() => remove(hex)}
          >
            <X aria-hidden />
          </button>
        </span>
      ))}
      <button
        type="button"
        title={addLabel}
        aria-label={addLabel}
        disabled={included || full}
        className="sw add"
        onClick={() => add(currentHex)}
      >
        <Plus aria-hidden />
      </button>
      {colors.join() !== DEFAULT_COLORS.join() && (
        <Button variant="ghost" size="sm" onClick={reset}>
          <RotateCcw />
          Restore original
        </Button>
      )}
    </div>
  );
}
