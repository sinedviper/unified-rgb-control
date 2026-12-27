import { Search } from 'lucide-react';

export interface Option {
  value: string;
  label: string;
}

/** Options that are called the same as their value. */
export function named(any: string, values: string[]): Option[] {
  return [
    { value: '', label: any },
    ...values.map((value) => ({ value, label: value })),
  ];
}

export function SearchField({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="relative min-w-56 flex-1">
      <Search
        className="absolute top-2.5 left-3 size-4 text-muted-foreground"
        aria-hidden
      />
      <input
        type="search"
        aria-label={label}
        placeholder={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="h-9 w-full rounded-md border bg-card pr-3 pl-9 outline-none focus-visible:border-ring"
      />
    </label>
  );
}

export function Filter({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: Option[];
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <select
      aria-label={label}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      className="h-9 rounded-md border bg-card px-3 outline-none focus-visible:border-ring"
    >
      {options.map((option) => (
        <option key={option.value} value={option.value}>
          {option.label}
        </option>
      ))}
    </select>
  );
}
