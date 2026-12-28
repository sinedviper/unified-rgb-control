import { Search } from 'lucide-react';
import { tName } from '@/i18n';
import { Field } from '@/components/ui/field';
import { Select } from '@/components/ui/select';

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
    <Field
      type="search"
      icon={Search}
      label={label}
      placeholder={label}
      className="min-w-56 flex-1"
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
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
    <Select
      label={label}
      className="min-w-36"
      value={value}
      options={options.map((option) => ({
        ...option,
        label: tName(option.label),
      }))}
      onChange={onChange}
    />
  );
}
