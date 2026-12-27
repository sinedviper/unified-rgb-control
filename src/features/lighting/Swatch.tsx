import type { Rgb } from '@/services/backend';
import { toHex } from './color';

export function Swatch({ color }: { color: Rgb }) {
  return (
    <span
      role="img"
      aria-label={`Current color ${toHex(color)}`}
      className="block size-4 shrink-0 rounded-full border transition-colors"
      style={{ backgroundColor: toHex(color) }}
    />
  );
}
