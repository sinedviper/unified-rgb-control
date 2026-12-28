import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { t } from '@/i18n';
import type { CurvePoint, Fan, FanCurve } from '@/services/backend';
import { speedAt, withEnds, type Limits } from './curves';

const LEFT = 40;
const RIGHT = 16;
const TOP = 26;
const BOTTOM = 26;

const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, 1],
  ArrowDown: [0, -1],
};

/** Fills its parent. The marker shows a target, not a measured speed. */
export function CurveChart({
  fan,
  curve,
  limits,
  temperature,
  isFixed,
  onMove,
}: {
  fan: Fan;
  curve: FanCurve;
  limits: Limits;
  /** Of the processor now. Null if not known. */
  temperature: number | null;
  /** Without points to move. */
  isFixed: boolean;
  onMove: (index: number, target: CurvePoint) => void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [{ width, height }, setSize] = useState({ width: 600, height: 300 });

  useEffect(() => {
    const observer = new ResizeObserver(([entry]) =>
      setSize({
        width: Math.max(entry.contentRect.width, 200),
        height: Math.max(entry.contentRect.height, 120),
      }),
    );
    observer.observe(box.current!);
    return () => observer.disconnect();
  }, []);

  const across = width - LEFT - RIGHT;
  const down = height - TOP - BOTTOM;
  const x = (degrees: number) => LEFT + (degrees / 100) * across;
  const y = (speed: number) => TOP + (1 - speed / 100) * down;
  const right = width - RIGHT;

  function drag(event: React.PointerEvent, index: number) {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const area = box.current!.getBoundingClientRect();
    onMove(index, {
      temperature: ((event.clientX - area.left - LEFT) / across) * 100,
      speed: (1 - (event.clientY - area.top - TOP) / down) * 100,
    });
  }

  function press(event: KeyboardEvent, index: number) {
    const step = ARROWS[event.key];
    if (!step) return;
    event.preventDefault();
    const size = event.shiftKey ? 5 : 1;
    const point = curve[index];
    onMove(index, {
      temperature: point.temperature + step[0] * size,
      speed: point.speed + step[1] * size,
    });
  }

  const now = temperature === null ? null : Math.min(temperature, 100);
  const target = now === null ? null : speedAt(curve, now);
  const isHot = now !== null && now > 70;

  return (
    <div ref={box} className="chart">
      <svg
        viewBox={`0 0 ${width} ${height}`}
        role="group"
        aria-label={t('{name}: speed by processor temperature', {
          name: fan.name,
        })}
      >
        {[0, 25, 50, 75, 100].map((speed) => (
          <g key={speed}>
            <line
              x1={LEFT}
              x2={right}
              y1={y(speed)}
              y2={y(speed)}
              stroke="var(--border)"
            />
            <text x={LEFT - 8} y={y(speed) + 4} textAnchor="end">
              {speed}%
            </text>
          </g>
        ))}
        {[0, 20, 40, 60, 80, 100].map((degrees) => (
          <text
            key={degrees}
            x={x(degrees)}
            y={height - 6}
            textAnchor={degrees === 100 ? 'end' : 'middle'}
          >
            {degrees}°
          </text>
        ))}

        <rect
          x={LEFT}
          y={y(fan.minSpeed)}
          width={across}
          height={y(0) - y(fan.minSpeed)}
          fill="var(--well)"
        />
        <line
          x1={LEFT}
          x2={right}
          y1={y(fan.minSpeed)}
          y2={y(fan.minSpeed)}
          stroke="var(--input)"
          strokeDasharray="3 4"
        />
        <text x={x(95) - 8} y={y(fan.minSpeed) + 17} textAnchor="end">
          {t('Lowest speed {speed}%', { speed: fan.minSpeed })}
        </text>
        {fan.isCritical && (
          <>
            <line
              x1={x(limits.fullSpeedBy)}
              x2={x(limits.fullSpeedBy)}
              y1={TOP - 8}
              y2={y(0)}
              stroke="var(--input)"
              strokeDasharray="3 4"
            />
            <text x={x(limits.fullSpeedBy) + 4} y={TOP - 13} textAnchor="end">
              {t('Always 100% by {temperature}°', {
                temperature: limits.fullSpeedBy,
              })}
            </text>
          </>
        )}

        <polyline
          points={withEnds(curve)
            .map((point) => `${x(point.temperature)},${y(point.speed)}`)
            .join(' ')}
          fill="none"
          stroke="var(--primary-line)"
          strokeWidth="2.5"
          strokeLinejoin="round"
        />

        {now !== null && target !== null && (
          <g pointerEvents="none">
            <line
              x1={x(now)}
              x2={x(now)}
              y1={TOP}
              y2={y(0)}
              stroke="var(--foreground)"
            />
            <rect
              x={x(now) - 5}
              y={y(target) - 5}
              width="10"
              height="10"
              transform={`rotate(45 ${x(now)} ${y(target)})`}
              fill="var(--popover)"
              stroke="var(--foreground)"
              strokeWidth="2"
            />
            <text
              className="now"
              x={x(now) + (isHot ? -10 : 10)}
              y={TOP + 12}
              textAnchor={isHot ? 'end' : 'start'}
            >
              {t('Now {temperature} °C, {speed}%', {
                temperature: temperature!,
                speed: target,
              })}
            </text>
          </g>
        )}

        {!isFixed &&
          curve.map((point, index) => (
            <g
              key={index}
              role="button"
              tabIndex={0}
              aria-label={t(
                'Point {number}: {temperature} °C, {speed}%. Move it with the arrow keys.',
                {
                  number: index + 1,
                  temperature: point.temperature,
                  speed: point.speed,
                },
              )}
              className="pt"
              onPointerDown={(event) =>
                event.currentTarget.setPointerCapture(event.pointerId)
              }
              onPointerMove={(event) => drag(event, index)}
              onKeyDown={(event) => press(event, index)}
            >
              {/* Easier to hit than the point itself. */}
              <circle
                className="reach"
                cx={x(point.temperature)}
                cy={y(point.speed)}
                r="15"
                fill="transparent"
              />
              <circle
                className="knob"
                cx={x(point.temperature)}
                cy={y(point.speed)}
                r="8"
              />
            </g>
          ))}
      </svg>
    </div>
  );
}
