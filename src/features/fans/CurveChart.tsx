import { useRef, useState } from 'react';
import type { CurvePoint, FanCurve } from '@/services/backend';

const WIDTH = 400;
const HEIGHT = 190;
const LEFT = 38;
const RIGHT = 12;
const TOP = 12;
const BOTTOM = 26;
const TICKS = [0, 25, 50, 75, 100];

const x = (temperature: number) =>
  LEFT + (temperature / 100) * (WIDTH - LEFT - RIGHT);
const y = (speed: number) =>
  HEIGHT - BOTTOM - (speed / 100) * (HEIGHT - TOP - BOTTOM);

/** The numbers are also in the inputs below, so it is hidden from readers. */
export function CurveChart({
  curve,
  onMove,
}: {
  curve: FanCurve;
  onMove: (index: number, target: CurvePoint) => void;
}) {
  const svg = useRef<SVGSVGElement>(null);
  const [active, setActive] = useState<number | null>(null);
  const first = curve[0];
  const last = curve[curve.length - 1];
  const line = [
    { temperature: 0, speed: first.speed },
    ...curve,
    { temperature: 100, speed: last.speed },
  ]
    .map((point) => `${x(point.temperature)},${y(point.speed)}`)
    .join(' ');

  function drag(event: React.PointerEvent, index: number) {
    const box = svg.current?.getBoundingClientRect();
    if (!box || !event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const across = ((event.clientX - box.left) / box.width) * WIDTH;
    const down = ((event.clientY - box.top) / box.height) * HEIGHT;
    onMove(index, {
      temperature: ((across - LEFT) / (WIDTH - LEFT - RIGHT)) * 100,
      speed: ((HEIGHT - BOTTOM - down) / (HEIGHT - TOP - BOTTOM)) * 100,
    });
  }

  const shown = active === null ? null : curve[active];
  return (
    <svg
      ref={svg}
      viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
      className="w-full select-none"
      aria-hidden
    >
      {TICKS.map((tick) => (
        <g key={tick} className="fill-muted-foreground text-[11px]">
          <line
            x1={LEFT}
            x2={WIDTH - RIGHT}
            y1={y(tick)}
            y2={y(tick)}
            className="stroke-border"
          />
          <text x={LEFT - 6} y={y(tick) + 4} textAnchor="end">
            {tick}%
          </text>
          <text x={x(tick)} y={HEIGHT - 8} textAnchor="middle">
            {tick}°
          </text>
        </g>
      ))}
      <polyline
        points={line}
        fill="none"
        strokeWidth={2}
        strokeLinejoin="round"
        className="stroke-primary"
      />
      {curve.map((point, index) => (
        <g
          key={index}
          onPointerEnter={() => setActive(index)}
          onPointerLeave={() => setActive(null)}
          onPointerDown={(event) => {
            event.currentTarget.setPointerCapture(event.pointerId);
          }}
          onPointerMove={(event) => drag(event, index)}
          className="cursor-grab touch-none active:cursor-grabbing"
        >
          {/* Easier to hit than the point itself. */}
          <circle
            cx={x(point.temperature)}
            cy={y(point.speed)}
            r={14}
            fill="transparent"
          />
          <circle
            cx={x(point.temperature)}
            cy={y(point.speed)}
            r={active === index ? 6 : 5}
            strokeWidth={2}
            className="fill-primary stroke-popover"
          />
        </g>
      ))}
      {shown && (
        <text
          x={Math.min(WIDTH - 44, Math.max(LEFT + 40, x(shown.temperature)))}
          y={y(shown.speed) < 40 ? y(shown.speed) + 26 : y(shown.speed) - 13}
          textAnchor="middle"
          paintOrder="stroke"
          strokeWidth={4}
          className="pointer-events-none fill-foreground stroke-popover text-xs font-medium"
        >
          {shown.temperature} °C, {shown.speed}%
        </text>
      )}
    </svg>
  );
}
