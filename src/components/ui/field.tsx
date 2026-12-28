import { cn } from 'cn';
import type { LucideIcon } from 'lucide-react';
import { useState, type ComponentProps } from 'react';

export function Field({
  label,
  icon: Icon,
  className,
  ...props
}: ComponentProps<'input'> & { label: string; icon?: LucideIcon }) {
  return (
    <span className={cn('fld', className)}>
      {Icon && <Icon className="ic muted" aria-hidden />}
      <input aria-label={label} spellCheck={false} {...props} />
    </span>
  );
}

/** Reports a number when it is complete, not after each digit. Needs a `key`
 * with the value. */
export function NumberField({
  label,
  value,
  title,
  disabled,
  className,
  onChange,
}: {
  label: string;
  value: number;
  title?: string;
  disabled?: boolean;
  className?: string;
  onChange: (value: number) => void;
}) {
  const [text, setText] = useState(String(value));

  function finish() {
    if (text !== '' && Number(text) !== value) onChange(Number(text));
    // Shows the old value if the new one is refused or limited to the same.
    setText(String(value));
  }

  return (
    <span className={cn('fld num', className)}>
      <input
        inputMode="numeric"
        aria-label={label}
        title={title}
        disabled={disabled}
        value={text}
        onChange={(event) => setText(event.target.value.replace(/\D/g, ''))}
        onBlur={finish}
        onKeyDown={(event) => {
          if (event.key === 'Enter') event.currentTarget.blur();
        }}
      />
    </span>
  );
}
