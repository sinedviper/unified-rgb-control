import type {
  CurvePoint,
  Fan,
  FanChoice,
  FanCurve,
  FansView,
} from '@/services/backend';

/** In the order the backend lists the fans. */
export const FAN_SENSORS = [
  'cpuFan',
  'pump',
  'sysFan1',
  'sysFan2',
  'sysFan3',
] as const;

export type Limits = Pick<FansView, 'fullSpeedBy' | 'maxTemperature'>;

/** Moves one point as far as the rules of the backend allow. */
export function movePoint(
  curve: FanCurve,
  index: number,
  target: CurvePoint,
  fan: Fan,
  { fullSpeedBy, maxTemperature }: Limits,
): FanCurve {
  const isLast = index === curve.length - 1;
  const highest = fan.isCritical ? fullSpeedBy : maxTemperature;
  const before = curve[index - 1];
  const after = curve[index + 1];
  const temperature = clamp(
    target.temperature,
    before ? before.temperature + 1 : 0,
    after ? after.temperature - 1 : highest,
  );
  const speed =
    isLast && fan.isCritical
      ? 100
      : clamp(
          target.speed,
          before ? before.speed : fan.minSpeed,
          after ? after.speed : 100,
        );
  return curve.map((point, i) =>
    i === index ? { temperature, speed } : point,
  );
}

function clamp(value: number, min: number, max: number) {
  return Math.min(max, Math.max(min, Math.round(value)));
}

/** For comparing choices, and as a key. */
export function choiceKey(choice: FanChoice | null) {
  if (!choice) return '';
  return choice.type === 'own' ? `own-${choice.id}` : choice.type;
}

/** The speed of a fan that does not follow the temperature, or null. */
export function fixedSpeed(curve: FanCurve, fan: Fan) {
  const { speed } = curve[0];
  // Critical fans still have to reach full speed at the end.
  const points = fan.isCritical ? curve.slice(0, -1) : curve;
  return points.every((point) => point.speed === speed) ? speed : null;
}

export function fixedCurve(speed: number, fan: Fan): FanCurve {
  return [40, 60, 80, 90].map((temperature, index) => ({
    temperature,
    speed: index === 3 && fan.isCritical ? 100 : speed,
  }));
}
