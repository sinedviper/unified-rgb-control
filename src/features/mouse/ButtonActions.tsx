import { cn } from 'cn';
import { Select } from '@/components/ui/select';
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
    <section className="card mt-4 p-5">
      <h2 className="h2">Buttons</h2>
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
                pressed.includes(index) && 'bg-primary-soft',
              )}
            >
              <span className="w-20 font-medium">{name}</span>
              <Select
                label={`Action of ${name}`}
                className="w-57"
                value={actionId(action)}
                options={[
                  { value: 'factory', label: `Default (${FACTORY[index]})` },
                ]}
                groups={ACTION_GROUPS.map((group) => ({
                  label: group.label,
                  options: group.actions.map((option) => ({
                    value: actionId(option.action),
                    label: option.label,
                  })),
                }))}
                onChange={(id) => change(findAction(id))}
              />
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
