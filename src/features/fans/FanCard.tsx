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
    <section className="card p-5 text-sm">
      <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
        <div>
          <h3 className="lab">{fan.name}</h3>
          <p
            className="text-muted-foreground tabular-nums"
            title={
              turns === 0 ? 'Not turning, or nothing is connected' : undefined
            }
          >
            {turns ?? '–'} rpm
          </p>
        </div>
        <Choice
          legend={`How ${fan.name} is controlled`}
          hideLegend
          options={MODES}
          value={isFixed}
          onChange={setMode}
        />
      </div>
      {isFixed ? (
        <div className="mt-5">
          <Slider
            label="Speed"
            min={fan.minSpeed}
            value={speed}
            onChange={(next) => onChange(fixedCurve(next, fan))}
          />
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
                      <NumberField
                        className="w-full"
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
