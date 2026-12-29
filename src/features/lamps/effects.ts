/**
 * How every effect looks, for a grid of lamps. This is a sketch of the pattern,
 * not a recording of a device.
 */

/** Position from 0 to 1, time in seconds, column and row, number of columns. */
type Pattern = (
  x: number,
  y: number,
  t: number,
  column: number,
  row: number,
  columns: number,
) => number | { hue: number };

const { sin, cos, PI, abs, max, floor, hypot, atan2, exp } = Math;

function mod(a: number, n: number) {
  return ((a % n) + n) % n;
}
/** The same "random" number for the same seed. */
function noise(seed: number) {
  return mod(sin(seed * 127.1) * 43758.5, 1);
}
function crest(phase: number) {
  return 0.1 + 0.9 * max(0, sin(2 * PI * phase)) ** 2;
}
/** Lamps are wider apart than high. */
function centered(x: number, y: number) {
  return [(x - 0.5) * 2.4, y - 0.5] as const;
}

export const PATTERNS: Record<string, Pattern> = {
  breathing: (_x, _y, t) => 0.1 + 0.9 * (0.5 - 0.5 * cos((2 * PI * t) / 3)),
  colorCycle: (_x, _y, t) => ({ hue: t * 60 }),
  rainbow: (x, _y, t) => ({ hue: x * 320 - t * 90 }),
  wave: (x, _y, t) => crest(x * 1.4 - t * 0.5),
  verticalWave: (_x, y, t) => crest(y * 1.1 - t * 0.5),
  centerWave: (x, _y, t) => crest(abs(x - 0.5) * 2 - t * 0.5),
  diagonal: (x, y, t) => crest(x * 1.2 + y * 0.5 - t * 0.5),
  ripple: (x, y, t) =>
    0.08 + exp(-((hypot(...centered(x, y)) - mod(t, 2) * 0.8) ** 2) / 0.02),
  fountain: (x, y, t) => {
    const side = abs(x - 0.5) * 2;
    if (y <= side * side * 0.9) return 0.05;
    return 0.15 + 0.85 * mod(1 - y - t * 0.8 + side, 1) ** 2;
  },
  galaxy: (x, y, t) => {
    const [dx, dy] = centered(x, y);
    const r = hypot(dx, dy);
    const arms = max(0, cos(2 * atan2(dy, dx) + r * 9 - t * 2)) ** 3;
    return max(exp(-r * 7), arms * exp(-r * 0.9)) + 0.05;
  },
  rotation: (x, y, t) => {
    const [dx, dy] = centered(x, y);
    return 0.06 + 0.94 * (mod(atan2(dy, dx) - t * 2, 2 * PI) / (2 * PI)) ** 4;
  },
  windmill: (x, y, t) => {
    const [dx, dy] = centered(x, y);
    return 0.06 + 0.94 * max(0, cos(4 * (atan2(dy, dx) - t))) ** 3;
  },
  rain: (_x, y, t, column) => {
    const drop = t * (0.5 + noise(column)) + noise(column + 9) * 1.6;
    const tail = mod(drop, 1.6) - y;
    return tail > 0 && tail < 0.55 ? 1 - tail / 0.55 : 0.05;
  },
  flowers: (x, y, t) => {
    let light = 0.05;
    for (let k = 0; k < 5; k++) {
      const time = t * 0.45 + k / 5;
      const age = mod(time, 1);
      const seed = k + floor(time) * 7;
      const distance = hypot((x - noise(seed)) * 2.4, y - noise(seed + 3));
      const size = 0.12 + age * 0.35;
      light = max(light, exp(-((distance / size) ** 2)) * sin(PI * age));
    }
    return light;
  },
  staircase: (x, y, t) => {
    const step = mod(floor(x * 5) / 5 + t * 0.4, 1.2);
    if (abs(step - (1 - y)) < 0.16) return 1;
    return step > 1 - y ? 0.3 : 0.05;
  },
  singlePoint: (_x, _y, t, column, row, columns) => {
    const lamps = columns * 4;
    const point = mod(floor(t * 1.5) * 17 + 24, lamps);
    const lamp = column + row * columns;
    if (lamp === point) return 1;
    return lamp === mod(point - 17, lamps) ? 1 - mod(t * 1.5, 1) : 0.05;
  },
  grid: (_x, _y, t, column, row, columns) =>
    column === floor(mod(t * 0.35, 1) * columns) ||
    column === floor(mod(t * 0.35 + 0.5, 1) * columns) ||
    row === floor(mod(t * 0.5, 1) * 4)
      ? 1
      : 0.07,
  flowingLight: (x, _y, t) =>
    0.05 + 0.95 * max(0, 1 - mod(t * 0.5 - x, 1) * 1.8) ** 2,
  flashing: (_x, _y, t) => (mod(t, 1) < 0.5 ? 1 : 0.06),
  doubleFlash: (_x, _y, t) => {
    const phase = mod(t, 1.4);
    return phase < 0.14 || (phase > 0.28 && phase < 0.42) ? 1 : 0.06;
  },
  marquee: (_x, _y, t, column) =>
    mod(column - floor(t * 4), 3) === 0 ? 1 : 0.1,
  meteor: (x, _y, t) => {
    const tail = mod(t * 0.9, 1.7) - x;
    return tail > 0 && tail < 0.5 ? (1 - tail / 0.5) ** 2 : 0.04;
  },
  rhythm: (_x, y, t, column) => {
    const level = 0.25 + 0.75 * abs(sin(t * (2 + noise(column)) + column));
    return 1 - y < level ? 1 : 0.06;
  },
};

/** The moment that shows an effect best while it stands still. */
const POSES: Record<string, number> = {
  breathing: 1.2,
  flashing: 0.2,
  ripple: 0.55,
  fountain: 0.3,
  doubleFlash: 0.05,
  flowers: 1.1,
  meteor: 0.75,
  flowingLight: 1.4,
  rain: 0.9,
};

export function pose(effect: string) {
  return POSES[effect] ?? 0.5;
}

/** All lamps of a zone change together. */
export const WHOLE_ZONE = [
  'breathing',
  'colorCycle',
  'flashing',
  'doubleFlash',
];

/** "doubleFlash" is shown as "Double flash". */
export function effectName(effect: string) {
  const words = effect.replace(
    /[A-Z]/g,
    (letter) => ` ${letter.toLowerCase()}`,
  );
  return words[0].toUpperCase() + words.slice(1);
}
