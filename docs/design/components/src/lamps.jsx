import React, { useEffect, useRef } from 'react';
// One function per effect: (x, y, t, col, row) -> brightness 0..1, or [brightness, hue].
// x and y run 0..1. This is a sketch of the pattern, not a recording of the device.
const { sin, cos, PI, abs, max, min, floor, hypot, atan2, exp } = Math;
const mod = (a, n) => ((a % n) + n) % n, h1 = n => mod(sin(n * 127.1) * 43758.5, 1), w = (v, p = 2) => .1 + .9 * max(0, sin(2 * PI * v)) ** p;
export const FX = {
  Static: () => 1,
  Breathing: (x, y, t) => .1 + .9 * (.5 - .5 * cos(2 * PI * t / 3)),
  'Color cycle': (x, y, t) => [1, t * 60],
  Rainbow: (x, y, t) => [1, x * 320 - t * 90],
  Wave: (x, y, t) => w(x * 1.4 - t * .5),
  'Vertical wave': (x, y, t) => w(y * 1.1 - t * .5),
  Ripple: (x, y, t) => .08 + exp(-((hypot((x - .5) * 2.4, y - .5) - mod(t, 2) * .8) ** 2) / .02),
  Fountain: (x, y, t) => { const a = abs(x - .5) * 2, top = a * a * .9, d = mod(1 - y - t * .8 + a, 1); return y > top ? .15 + .85 * d ** 2 : .05; },
  Galaxy: (x, y, t) => { const X = (x - .5) * 2.4, Y = y - .5, r = hypot(X, Y); return max(exp(-r * 7), max(0, cos(2 * atan2(Y, X) + r * 9 - t * 2)) ** 3 * exp(-r * .9)) + .05; },
  Rotation: (x, y, t) => { const d = mod(atan2(y - .5, (x - .5) * 2.4) - t * 2, 2 * PI); return .06 + .94 * (d / (2 * PI)) ** 4; },
  Rain: (x, y, t, i) => { const d = mod(t * (.5 + h1(i)) + h1(i + 9) * 1.6, 1.6) - y; return d > 0 && d < .55 ? 1 - d / .55 : .05; },
  Flowers: (x, y, t) => { let v = .05; for (let k = 0; k < 5; k++) { const p = mod(t * .45 + k / 5, 1), n = k + floor(t * .45 + k / 5) * 7; v = max(v, exp(-((hypot((x - h1(n)) * 2.4, y - h1(n + 3)) / (.12 + p * .35)) ** 2)) * sin(PI * p)); } return v; },
  Diagonal: (x, y, t) => w(x * 1.2 + y * .5 - t * .5),
  Windmill: (x, y, t) => .06 + .94 * max(0, cos(4 * (atan2(y - .5, (x - .5) * 2.4) - t))) ** 3,
  Staircase: (x, y, t) => { const s = floor(x * 5) / 5; return abs(mod(s + t * .4, 1.2) - (1 - y)) < .16 ? 1 : mod(s + t * .4, 1.2) > 1 - y ? .3 : .05; },
  'Single point': (x, y, t, i, j, W) => { const n = mod(floor(t * 1.5) * 17 + 24, W * 4), p = mod(t * 1.5, 1); return i + j * W === n ? 1 : i + j * W === mod(n - 17, W * 4) ? 1 - p : .05; },
  Grid: (x, y, t, i, j, W) => (i === floor(mod(t * .35, 1) * W) || i === floor(mod(t * .35 + .5, 1) * W) || j === floor(mod(t * .5, 1) * 4)) ? 1 : .07,
  'Flowing light': (x, y, t) => { const d = mod(t * .5 - x, 1); return .05 + .95 * max(0, 1 - d * 1.8) ** 2; },
  Flashing: (x, y, t) => mod(t, 1) < .5 ? 1 : .06,
  'Double flash': (x, y, t) => { const p = mod(t, 1.4); return p < .14 || (p > .28 && p < .42) ? 1 : .06; },
  Marquee: (x, y, t, i) => mod(i - floor(t * 4), 3) === 0 ? 1 : .1,
  Meteor: (x, y, t) => { const d = mod(t * .9, 1.7) - x; return d > 0 && d < .5 ? (1 - d / .5) ** 2 : .04; },
};
const POSE = { Breathing:1.2, Flashing:.2, Ripple:.55, Fountain:.3, 'Double flash':.05, Flowers:1.1, Meteor:.75, 'Flowing light':1.4, Rain:.9 };
export const reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const rgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));

/* play=false draws one still pose. Nothing runs unless the user points at it or an apply is in progress. */
export function Lamps({ effect = 'Static', color = '#fff', cols = 14, rows = 1, gap = 2, play, speed = 50, level = 100, className = 'lamp', off }) {
  const ref = useRef();
  useEffect(() => {
    const el = ref.current, g = el.getContext('2d'); let raf, last = 0, T = POSE[effect] ?? .5;
    const draw = t => {
      const r = devicePixelRatio || 1, W = el.clientWidth, H = el.clientHeight; if (!W) return;
      if (el.width !== W * r | 0) { el.width = W * r | 0; el.height = H * r | 0; }
      g.setTransform(r, 0, 0, r, 0, 0); g.clearRect(0, 0, W, H);
      const f = FX[effect] || FX.Static, cw = (W + gap) / cols, ch = (H + gap) / rows, c = rgb(color);
      for (let j = 0; j < rows; j++) for (let i = 0; i < cols; i++) {
        const v = f((i + .5) / cols, (j + .5) / rows, t, i, j, cols), a = min(1, max(0, Array.isArray(v) ? v[0] : v)) * (off ? 0 : .25 + .75 * level / 100);
        const off0 = [44, 45, 49];
        g.fillStyle = `rgb(${off0})`; g.beginPath(); g.roundRect(i * cw, j * ch, cw - gap, ch - gap, min(3, ch / 3)); g.fill();
        g.globalAlpha = a; g.fillStyle = Array.isArray(v) ? `hsl(${v[1]} 95% 60%)` : `rgb(${c})`; g.fill(); g.globalAlpha = 1;
      }
    };
    draw(T); const ro = new ResizeObserver(() => draw(T)); ro.observe(el);
    if (play && !reduced()) { const loop = n => { raf = requestAnimationFrame(loop); if (n - last < 33) return; T += last ? min(.1, (n - last) / 1000) * (.4 + speed / 60) : 0; last = n; draw(T); }; raf = requestAnimationFrame(loop); }
    return () => { cancelAnimationFrame(raf); ro.disconnect(); };
  }, [effect, color, cols, rows, play, speed, level, off]);
  return <canvas ref={ref} className={className} aria-hidden="true" />;
}
const WHOLE = ['Breathing', 'Color cycle', 'Flashing', 'Double flash']; // the whole zone changes together
/* One zone. state: undefined | 'wait' (not confirmed yet) | 'gone' (asleep or missing: outline only, never lit) */
export function Lamp({ light, state, cols = 10, play }) {
  if (state === 'gone') return <span className="lamp gone" />;
  if (state === 'wait' || !light || light.effect === 'Off') return <span className="lamp off" />;
  if (light.effect === 'Static') return <span className="lamp" style={{ background: light.color }} />;
  return <Lamps effect={light.effect} color={light.color} cols={WHOLE.includes(light.effect) ? 1 : cols} play={play} speed={light.speed} />;
}
