import { Check } from 'lucide-react';
import { useId } from 'react';

/** A few options of which one is chosen. */
export function Choice<T extends string | boolean | number | null>({
  legend,
  hideLegend,
  options,
  value,
  disabled,
  onChange,
}: {
  legend: string;
  hideLegend?: boolean;
  /** A tag is a word behind the label. */
  options: { value: T; label: string; tag?: string }[];
  value: T;
  disabled?: boolean;
  onChange: (value: T) => void;
}) {
  const name = useId();
  return (
    <fieldset disabled={disabled} className="min-w-0">
      <legend className={hideLegend ? 'sr-only' : 'lab mb-2'}>{legend}</legend>
      <div className="seg">
        {options.map((option) => (
          <label key={option.label}>
            <input
              type="radio"
              name={name}
              className="sr-only"
              checked={value === option.value}
              onChange={() => onChange(option.value)}
            />
            {value === option.value && <Check aria-hidden />}
            {option.label}
            {option.tag && <span className="tag">{option.tag}</span>}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
