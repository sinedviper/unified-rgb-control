import { useState } from 'react';
import type { CurvePoint, Fan, FanCurve } from '@/services/backend';
import { CurveChart } from './CurveChart';
import { fixedCurve, fixedSpeed, movePoint, type Limits } from './curves';

export function FanCard({
  fan,
  curve,
  usualCurve,
  limits,
  turns,
  onChange,
}: {
  fan: Fan;
  curve: FanCurve;
  /** To start from when the speed was fixed before. */
  usualCurve: FanCurve;
  limits: Limits;
  /** Per minute, measured now. Null if not known. */
  turns: number | null;
  onChange: (curve: FanCurve) => void;
}) {
  const fixed = fixedSpeed(curve, fan);
  const [isFixed, setIsFixed] = useState(fixed !== null);
  const [lastCurve, setLastCurve] = useState(
    fixed === null ? curve : usualCurve,
  );
  const speed = fixed ?? curve[1].speed;

  function move(index: number, target: CurvePoint) {
    onChange(movePoint(curve, index, target, fan, limits));
  }

  function setMode(toFixed: boolean) {
    if (toFixed === isFixed) return;
    setIsFixed(toFixed);
    if (toFixed) setLastCurve(curve);
    onChange(toFixed ? fixedCurve(speed, fan) : lastCurve);
  }

  return (
    <section className="rounded-xl border bg-card p-5 text-sm">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h3 className="font-medium">{fan.name}</h3>
          <p
            className="text-muted-foreground tabular-nums"
            title={
              turns === 0 ? 'Not turning, or nothing is connected' : undefined
            }
          >
            {turns ?? '–'} rpm
          </p>
        </div>
        <div
          role="group"
          aria-label={`How ${fan.name} is controlled`}
          className="flex rounded-md border p-0.5"
        >
          {[true, false].map((mode) => (
            <button
              key={String(mode)}
              type="button"
              aria-pressed={mode === isFixed}
              onClick={() => setMode(mode)}
              className="rounded px-2.5 py-1 text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring aria-pressed:bg-accent aria-pressed:text-foreground"
            >
              {mode ? 'Fixed speed' : 'By temperature'}
            </button>
          ))}
        </div>
      </div>
      {isFixed ? (
        <div className="mt-5">
          <label className="block">
            <span className="flex items-baseline gap-2">
              <span className="font-display text-3xl font-semibold tabular-nums">
                {speed}%
              </span>
              <span className="text-muted-foreground">of full speed</span>
            </span>
            <input
              type="range"
              aria-label={`Speed of ${fan.name}`}
              min={fan.minSpeed}
              max={100}
              value={speed}
              onChange={(event) =>
                onChange(fixedCurve(Number(event.target.value), fan))
              }
              className="mt-4 w-full cursor-pointer accent-primary"
            />
          </label>
          <p className="mt-3 text-muted-foreground">
            At least {fan.minSpeed}%.
            {fan.isCritical &&
              ' It cools the processor, so above 80 °C it speeds up to 100%.'}
          </p>
        </div>
      ) : (
        <>
          <p className="mt-2 min-h-10 text-muted-foreground">
            Drag the points or enter numbers. At least {fan.minSpeed}%
            {fan.isCritical && `, and 100% from ${limits.fullSpeedBy} °C`}.
          </p>
          <div className="mt-3">
            <CurveChart curve={curve} onMove={move} />
          </div>
          <table className="mt-3 w-full table-fixed text-center">
            <tbody>
              {(['temperature', 'speed'] as const).map((field) => (
                <tr key={field}>
                  <th
                    scope="row"
                    className="w-16 py-1 text-left font-normal text-muted-foreground"
                  >
                    {field === 'temperature' ? '°C' : 'Speed, %'}
                  </th>
                  {curve.map((point, index) => (
                    <td key={index} className="px-1 py-1">
                      <NumberInput
                        key={point[field]}
                        label={`${fan.name}, point ${index + 1}, ${field}`}
                        value={point[field]}
                        onChange={(value) =>
                          move(index, { ...point, [field]: value })
                        }
                      />
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </section>
  );
}

/** Reports a number when it is complete, not after each digit. */
function NumberInput({
  label,
  value,
  onChange,
}: {
  label: string;
  value: number;
  onChange: (value: number) => void;
}) {
  const [text, setText] = useState(String(value));

  function finish() {
    if (text !== '' && Number(text) !== value) onChange(Number(text));
    // Shows the old value if the new one is limited to the same.
    setText(String(value));
  }

  return (
    <input
      inputMode="numeric"
      aria-label={label}
      value={text}
      onChange={(event) => setText(event.target.value.replace(/\D/g, ''))}
      onBlur={finish}
      onKeyDown={(event) => {
        if (event.key === 'Enter') event.currentTarget.blur();
      }}
      className="h-7 w-full max-w-14 rounded border bg-background px-1 text-center outline-none focus-visible:border-ring"
    />
  );
}
