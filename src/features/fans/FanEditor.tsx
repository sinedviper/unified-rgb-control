import { useState } from 'react';
import { Choice } from '@/components/ui/choice';
import { NumberField } from '@/components/ui/field';
import { Slider } from '@/components/ui/slider';
import type { CurvePoint, Fan, FanCurve } from '@/services/backend';
import { CurveChart } from './CurveChart';
import { fixedCurve, fixedSpeed, movePoint, type Limits } from './curves';

const MODES = [
  { value: true, label: 'Fixed speed' },
  { value: false, label: 'By temperature' },
];

/** Needs a `key` per fan and profile, because it keeps the chosen mode. */
export function FanEditor({
  fan,
  curve,
  usualCurve,
  limits,
  temperature,
  onChange,
}: {
  fan: Fan;
  curve: FanCurve;
  /** To start from when the speed was fixed before. */
  usualCurve: FanCurve;
  limits: Limits;
  /** Of the processor now. Null if not known. */
  temperature: number | null;
  onChange: (curve: FanCurve) => void;
}) {
  const fixed = fixedSpeed(curve, fan);
  const [isFixed, setIsFixed] = useState(fixed !== null);
  const [lastCurve, setLastCurve] = useState(
    fixed === null ? curve : usualCurve,
  );
  const speed = fixed ?? curve[1].speed;

  function move(index: number, target: CurvePoint) {
    const next = movePoint(curve, index, target, fan, limits);
    if (JSON.stringify(next) !== JSON.stringify(curve)) onChange(next);
  }

  function setMode(toFixed: boolean) {
    setIsFixed(toFixed);
    if (toFixed) setLastCurve(curve);
    onChange(toFixed ? fixedCurve(speed, fan) : lastCurve);
  }

  return (
    <section className="card fan-editor" aria-label={fan.name}>
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="h2 flex-1">{fan.name}</h2>
        <Choice
          legend={`How ${fan.name} is controlled`}
          hideLegend
          options={MODES}
          value={isFixed}
          onChange={setMode}
        />
      </div>
      <CurveChart
        fan={fan}
        curve={curve}
        limits={limits}
        temperature={temperature}
        isFixed={isFixed}
        onMove={move}
      />
      {isFixed ? (
        <div className="max-w-140">
          <Slider
            label="Speed"
            min={fan.minSpeed}
            value={speed}
            onChange={(next) => onChange(fixedCurve(next, fan))}
          />
        </div>
      ) : (
        <div className="pts">
          <span className="small muted">Point</span>
          {curve.map((_, index) => (
            <span key={index} className="small muted text-right" aria-hidden>
              {index + 1}
            </span>
          ))}
          <span>Heat, °C</span>
          {curve.map((point, index) => (
            <NumberField
              key={`${index} ${point.temperature}`}
              label={`Point ${index + 1}, temperature`}
              value={point.temperature}
              onChange={(temperature) => move(index, { ...point, temperature })}
            />
          ))}
          <span>Speed, %</span>
          {curve.map((point, index) => (
            <NumberField
              key={`${index} ${point.speed}`}
              label={`Point ${index + 1}, speed`}
              value={point.speed}
              disabled={fan.isCritical && index === curve.length - 1}
              onChange={(next) => move(index, { ...point, speed: next })}
            />
          ))}
        </div>
      )}
      <p className="small muted">
        {fan.isCritical
          ? `To protect the processor, this one never runs below ${fan.minSpeed}% and always reaches 100% by ${limits.fullSpeedBy} °C${isFixed ? ', also at a fixed speed' : ''}.`
          : `Runs at ${fan.minSpeed}% or more.`}
      </p>
    </section>
  );
}
