import { cn } from 'cn';
import type { FanCurve } from '@/services/backend';
import { withEnds } from './curves';

/** A curve in miniature. */
export function Spark({
  curve,
  className = 'h-6.5',
}: {
  curve: FanCurve;
  className?: string;
}) {
  return (
    <svg
      viewBox="0 0 100 100"
      preserveAspectRatio="none"
      className={cn('w-full', className)}
      aria-hidden
    >
      <polyline
        points={withEnds(curve)
          .map(
            ({ temperature, speed }) => `${temperature},${98 - speed * 0.96}`,
          )
          .join(' ')}
        fill="none"
        stroke="var(--foreground)"
        strokeWidth="1.5"
        vectorEffect="non-scaling-stroke"
      />
    </svg>
  );
}
