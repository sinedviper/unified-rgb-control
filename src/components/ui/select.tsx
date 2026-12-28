import { cn } from 'cn';
import { Check, ChevronDown } from 'lucide-react';
import { Select as Radix } from 'radix-ui';

export interface SelectOption {
  value: string;
  label: string;
  /** A quiet word behind the label. */
  tag?: string;
}

export interface SelectGroup {
  label: string;
  options: SelectOption[];
}

/** Radix does not allow empty values. */
const PREFIX = ':';

export function Select({
  label,
  value,
  options,
  groups = [],
  disabled,
  className,
  onChange,
}: {
  label: string;
  value: string;
  options: SelectOption[];
  groups?: SelectGroup[];
  disabled?: boolean;
  className?: string;
  onChange: (value: string) => void;
}) {
  const current = [...options, ...groups.flatMap((g) => g.options)].find(
    (option) => option.value === value,
  );
  return (
    <Radix.Root
      value={PREFIX + value}
      disabled={disabled}
      onValueChange={(next) => onChange(next.slice(PREFIX.length))}
    >
      <Radix.Trigger aria-label={label} className={cn('sel', className)}>
        <span title={current?.label}>
          <Radix.Value />
        </span>
        {current?.tag && <span className="muted cap">{current.tag}</span>}
        <ChevronDown className="ic" aria-hidden />
      </Radix.Trigger>
      <Radix.Portal>
        <Radix.Content position="popper" sideOffset={6} className="pop list">
          <Radix.Viewport>
            <Options options={options} />
            {groups.map((group) => (
              <Radix.Group key={group.label}>
                <Radix.Label className="muted cap px-2.5 pt-2 pb-1">
                  {group.label}
                </Radix.Label>
                <Options options={group.options} />
              </Radix.Group>
            ))}
          </Radix.Viewport>
        </Radix.Content>
      </Radix.Portal>
    </Radix.Root>
  );
}

function Options({ options }: { options: SelectOption[] }) {
  return options.map(({ value, label, tag }) => (
    <Radix.Item key={value} value={PREFIX + value} className="opt">
      <Radix.ItemText>{label}</Radix.ItemText>
      {tag && <span className="muted cap">{tag}</span>}
      <Radix.ItemIndicator className="ck">
        <Check className="ic" aria-hidden />
      </Radix.ItemIndicator>
    </Radix.Item>
  ));
}
