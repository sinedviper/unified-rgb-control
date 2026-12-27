import { cn } from 'cn';
import type { MouseAction } from '@/services/backend';
import {
  ACTION_GROUPS,
  actionId,
  FACTORY,
  findAction,
  FIRST_BUTTON,
} from './actions';
import { ShortcutInput } from './ShortcutInput';

export function ButtonActions({
  buttons,
  pressed,
  onChange,
}: {
  buttons: MouseAction[];
  pressed: number[];
  onChange: (buttons: MouseAction[]) => void;
}) {
  return (
    <section className="mt-6 rounded-xl border bg-card p-5 text-sm">
      <h2 className="font-medium">Buttons</h2>
      <p className="mt-1 text-muted-foreground">
        Press a button on the mouse to see which row it is. DPI, media and
        keyboard actions work while this app runs, also in the tray.
      </p>
      <ul className="mt-4 divide-y">
        {buttons.map((action, index) => {
          const name = `Button ${index + FIRST_BUTTON}`;
          const change = (next: MouseAction) =>
            onChange(buttons.map((old, i) => (i === index ? next : old)));
          return (
            <li
              key={index}
              className={cn(
                'flex flex-wrap items-center gap-x-4 gap-y-2 rounded-md px-3 py-3 transition-colors',
                pressed.includes(index) && 'bg-primary/25',
              )}
            >
              <span className="w-20 font-medium">{name}</span>
              <select
                aria-label={`Action of ${name}`}
                value={actionId(action)}
                onChange={(event) => change(findAction(event.target.value))}
                className="h-9 w-52 rounded-md border bg-background px-3 outline-none focus-visible:border-ring"
              >
                <option value="factory">Default ({FACTORY[index]})</option>
                {ACTION_GROUPS.map((group) => (
                  <optgroup key={group.label} label={group.label}>
                    {group.actions.map((option) => (
                      <option
                        key={option.label}
                        value={actionId(option.action)}
                      >
                        {option.label}
                      </option>
                    ))}
                  </optgroup>
                ))}
              </select>
              {action.type === 'keys' && (
                <ShortcutInput
                  label={name}
                  value={action.shortcut}
                  onChange={(shortcut) => change({ type: 'keys', shortcut })}
                />
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
