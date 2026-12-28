import { useId, type CSSProperties } from 'react';

export function Slider({
  label,
  value,
  valueText = `${value}%`,
  min = 0,
  max = 100,
  hideLabel,
  disabled,
  onChange,
}: {
  label: string;
  /** Percent. */
  value: number;
  /** Shown instead of the percentage. */
  valueText?: string;
  min?: number;
  max?: number;
  /** Leaves out the row with the name and the value. */
  hideLabel?: boolean;
  disabled?: boolean;
  onChange: (value: number) => void;
}) {
  const id = useId();
  const share = ((value - min) / (max - min)) * 100;
  return (
    <div className="w-full">
      {!hideLabel && (
        <div className="flex items-center justify-between gap-2">
          <label htmlFor={id} className="lab">
            {label}
          </label>
          <span className="tn">{valueText}</span>
        </div>
      )}
      <input
        id={id}
        type="range"
        aria-label={hideLabel ? label : undefined}
        className="slider"
        min={min}
        max={max}
        value={value}
        aria-valuetext={valueText}
        disabled={disabled}
        style={{ '--v': `${share}%` } as CSSProperties}
        onChange={(event) => onChange(Number(event.target.value))}
      />
    </div>
  );
}
