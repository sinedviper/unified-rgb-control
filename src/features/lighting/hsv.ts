import type { Rgb } from '@/services/backend';

/** Hue in degrees, saturation and brightness from 0 to 1. */
export type Hsv = [number, number, number];

export function toHsv(color: Rgb): Hsv {
  const [r, g, b] = color.map((part) => part / 255);
  const max = Math.max(r, g, b);
  const range = max - Math.min(r, g, b);
  let hue = 0;
  if (range > 0) {
    if (max === r) hue = ((g - b) / range + 6) % 6;
    else if (max === g) hue = (b - r) / range + 2;
    else hue = (r - g) / range + 4;
  }
  return [hue * 60, max > 0 ? range / max : 0, max];
}

export function toRgb([hue, saturation, brightness]: Hsv): Rgb {
  const part = (offset: number) => {
    const k = (offset + hue / 60) % 6;
    const share = Math.max(0, Math.min(k, 4 - k, 1));
    return Math.round(255 * brightness * (1 - saturation * share));
  };
  return [part(5), part(3), part(1)];
}
