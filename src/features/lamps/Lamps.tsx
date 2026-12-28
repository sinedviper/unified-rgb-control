import { useEffect, useRef } from 'react';
import { toHex } from '@/features/lighting/color';
import type { Lighting, Rgb } from '@/services/backend';
import { PATTERNS, pose, WHOLE_ZONE } from './effects';
import type { LampState } from './rig';

const FRAME_MS = 33;
const GAP = 2;
const DARK = 'rgb(44 45 49)';

/** A grid of lamps. It stands still unless `play` is set. */
export function EffectLamps({
  effect,
  color,
  brightness = 100,
  speed = 50,
  columns = 14,
  rows = 1,
  play = false,
}: {
  effect: string;
  color: Rgb;
  brightness?: number;
  speed?: number;
  columns?: number;
  rows?: number;
  play?: boolean;
}) {
  const ref = useRef<HTMLCanvasElement>(null);
  const hex = toHex(color);

  useEffect(() => {
    const canvas = ref.current!;
    const context = canvas.getContext('2d')!;
    const pattern = PATTERNS[effect] ?? (() => 1);

    function draw(time: number) {
      const scale = window.devicePixelRatio;
      const { clientWidth: width, clientHeight: height } = canvas;
      if (width === 0) return;
      canvas.width = Math.round(width * scale); // Also clears it.
      canvas.height = Math.round(height * scale);
      context.scale(scale, scale);
      const stepX = (width + GAP) / columns;
      const stepY = (height + GAP) / rows;
      for (let row = 0; row < rows; row++) {
        for (let column = 0; column < columns; column++) {
          const light = pattern(
            (column + 0.5) / columns,
            (row + 0.5) / rows,
            time,
            column,
            row,
            columns,
          );
          const hasHue = typeof light === 'object';
          const level = hasHue ? 1 : Math.min(Math.max(light, 0), 1);
          context.beginPath();
          context.roundRect(
            column * stepX,
            row * stepY,
            stepX - GAP,
            stepY - GAP,
            Math.min(3, stepY / 3),
          );
          context.fillStyle = DARK;
          context.fill();
          context.globalAlpha = level * (0.25 + (0.75 * brightness) / 100);
          context.fillStyle = hasHue ? `hsl(${light.hue} 95% 60%)` : hex;
          context.fill();
          context.globalAlpha = 1;
        }
      }
    }

    let time = pose(effect);
    draw(time);
    const observer = new ResizeObserver(() => draw(time));
    observer.observe(canvas);

    let request = 0;
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (play && !still) {
      let last = performance.now();
      const loop = (now: number) => {
        request = requestAnimationFrame(loop);
        if (now - last < FRAME_MS) return;
        // Goes on where it was after the window has been hidden.
        time += (Math.min(now - last, 100) / 1000) * (0.4 + speed / 60);
        last = now;
        draw(time);
      };
      request = requestAnimationFrame(loop);
    }
    return () => {
      cancelAnimationFrame(request);
      observer.disconnect();
    };
  }, [effect, hex, brightness, speed, columns, rows, play]);

  return <canvas ref={ref} className="lamp" aria-hidden />;
}

/** The light of one zone. Dark while it is not known. */
export function Lamp({
  light,
  state,
  columns = 10,
  play,
}: {
  light: Lighting | null;
  state?: LampState;
  columns?: number;
  play?: boolean;
}) {
  if (state === 'gone') return <span className="lamp gone" />;
  if (state === 'waiting' || !light || light.type === 'off') {
    return <span className="lamp off" />;
  }
  if (light.type === 'static') {
    const share = 25 + light.brightness * 0.75;
    return (
      <span
        className="lamp"
        style={{
          background: `color-mix(in srgb, ${toHex(light.color)} ${share}%, var(--lamp-off))`,
        }}
      />
    );
  }
  return (
    <EffectLamps
      effect={light.effect}
      color={light.color}
      brightness={light.brightness}
      speed={light.speed}
      columns={WHOLE_ZONE.includes(light.effect) ? 1 : columns}
      play={play}
    />
  );
}
