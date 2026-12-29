import { Unplug } from 'lucide-react';
import { t } from '@/i18n';
import { Page } from '@/components/Page';
import { Message, Problems } from '@/components/ui/message';
import { Switch } from '@/components/ui/switch';
import { Battery } from '@/features/devices/Battery';
import { useBatteries } from '@/features/devices/useBatteries';
import { FACTORY } from '@/features/mouse/actions';
import { ButtonActions } from '@/features/mouse/ButtonActions';
import { DpiLevels } from '@/features/mouse/DpiLevels';
import { useMouse } from '@/features/mouse/useMouse';
import type { MouseSettings } from '@/services/backend';

export function MousePage() {
  const { view, error, change } = useMouse();
  const battery = useBatteries().find((b) => b.integrationId === 'logitech');
  // The mouse may have moved on to another level by itself.
  const settings = view?.settings && { ...view.settings, level: view.level };
  const problem = error ?? view?.problem;

  function start() {
    if (!view) return;
    const levels = view.storedLevels.length ? view.storedLevels : [view.dpi];
    void change({
      levels,
      level: Math.max(0, levels.indexOf(view.dpi)),
      buttons: FACTORY.map(() => ({ type: 'factory' })),
    });
  }

  function edit(changes: Partial<MouseSettings>) {
    if (settings) void change({ ...settings, ...changes });
  }

  const isWaiting = view !== null && !view.connected;
  return (
    <Page
      title="PRO 2 LIGHTSPEED"
      back={{ to: '/devices', label: t('Back to Devices') }}
      actions={
        <>
          <Battery battery={battery} />
          {isWaiting && (
            <span className="tag">
              <Unplug aria-hidden />
              {t('Not connected')}
            </span>
          )}
        </>
      }
    >
      <div className="flex max-w-225 flex-col gap-4">
        <Problems problems={problem ? [problem] : []} />
        {isWaiting && (
          <Message kind="info" title={t('Waiting for the mouse')}>
            {t('Switch it on, move it or press a button to wake it.')}{' '}
            {settings && t('Your changes are sent as soon as it answers.')}
          </Message>
        )}
        {view && (
          <div className="card row">
            <div className="flex-1">
              <p className="lab">{t('Set up the mouse with this app')}</p>
              <p className="small muted">
                {t(
                  'The memory of the mouse stays as it is. The app sends these settings each time the mouse is switched on.',
                )}
              </p>
            </div>
            <Switch
              label={t('Set up the mouse with this app')}
              checked={settings !== null}
              // It starts with the levels in the mouse.
              disabled={isWaiting && !settings}
              onChange={(on) => (on ? start() : void change(null))}
            />
          </div>
        )}
        {view && settings && (
          <>
            <DpiLevels view={view} settings={settings} onChange={edit} />
            <ButtonActions
              buttons={settings.buttons}
              pressed={view.pressed}
              onChange={(buttons) => edit({ buttons })}
            />
          </>
        )}
      </div>
    </Page>
  );
}
