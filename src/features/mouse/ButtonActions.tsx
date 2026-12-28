import { cn } from 'cn';
import { t } from '@/i18n';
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
    <section className="card">
      <div className="px-4 py-3">
        <h2 className="h2">{t('Buttons')}</h2>
        <p className="small muted">
          {t(
            'Press a button on the mouse and its row lights up here. DPI, media and keyboard actions work while the app runs, also in the tray.',
          )}
        </p>
      </div>
      <ul className="rows border-t">
        {buttons.map((action, index) => {
          const name = t('Button {number}', { number: index + FIRST_BUTTON });
          const isPressed = pressed.includes(index);
          const change = (next: MouseAction) =>
            onChange(buttons.map((old, i) => (i === index ? next : old)));
          return (
            <li key={index} className={cn('row flex-wrap', isPressed && 'hit')}>
              <span className="lab w-22">{name}</span>
              <Select
                label={t('Action of {name}', { name })}
                className="w-57"
                value={actionId(action)}
                options={[
                  {
                    value: 'factory',
                    label: t('Default ({action})', {
                      action: t(FACTORY[index]),
                    }),
                  },
                ]}
                groups={ACTION_GROUPS.map((group) => ({
                  label: t(group.label),
                  options: group.actions.map((option) => ({
                    value: actionId(option.action),
                    label: t(option.label),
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
              <span className="flex-1" />
              {isPressed && <span className="tag on">{t('Pressed now')}</span>}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
