import { useState, type KeyboardEvent } from 'react';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import type { Shortcut } from '@/services/backend';
import { keyName } from './actions';

const MODIFIERS = [
  { name: 'ctrl', label: 'Ctrl' },
  { name: 'shift', label: 'Shift' },
  { name: 'alt', label: 'Alt' },
  { name: 'win', label: 'Win' },
] as const;

const MODIFIER_CODE = /^(Control|Shift|Alt|Meta)(Left|Right)$/;

export function ShortcutInput({
  label,
  value,
  onChange,
}: {
  label: string;
  value: Shortcut;
  onChange: (value: Shortcut) => void;
}) {
  const [listening, setListening] = useState(false);

  function onKey(event: KeyboardEvent) {
    if (!listening) return;
    event.preventDefault();
    const isModifier = MODIFIER_CODE.test(event.code);
    // A modifier counts as the key only if it is released without another.
    if (event.repeat || isModifier !== (event.type === 'keyup')) return;
    setListening(false);
    onChange({
      ctrl: event.ctrlKey,
      shift: event.shiftKey,
      alt: event.altKey,
      win: event.metaKey,
      key: event.code,
    });
  }

  return (
    <div className="flex flex-wrap items-center gap-2">
      {MODIFIERS.map((modifier) => (
        <label
          key={modifier.name}
          className="rounded-md border px-2 py-1 text-xs transition-colors hover:bg-accent has-checked:border-foreground has-checked:bg-selected has-checked:font-semibold has-focus-visible:outline-2 has-focus-visible:outline-ring"
        >
          <input
            type="checkbox"
            className="sr-only"
            checked={value[modifier.name]}
            onChange={(event) =>
              onChange({ ...value, [modifier.name]: event.target.checked })
            }
          />
          {modifier.label}
        </label>
      ))}
      <Button
        size="sm"
        variant="outline"
        aria-label={t('Key for {label}', { label })}
        onClick={() => setListening(true)}
        onKeyDown={onKey}
        onKeyUp={onKey}
        onBlur={() => setListening(false)}
      >
        {listening
          ? t('Press a key…')
          : value.key
            ? keyName(value.key)
            : t('None')}
      </Button>
    </div>
  );
}
