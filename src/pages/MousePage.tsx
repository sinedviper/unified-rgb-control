import { Mouse } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';
import { Page } from '@/components/Page';
import { Problems } from '@/components/ui/message';
import { Switch } from '@/components/ui/switch';
import { FACTORY } from '@/features/mouse/actions';
import { ButtonActions } from '@/features/mouse/ButtonActions';
import { DpiLevels } from '@/features/mouse/DpiLevels';
import { useMouse } from '@/features/mouse/useMouse';
import type { MouseSettings } from '@/services/backend';

export function MousePage() {
  const { view, error, change } = useMouse();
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

  return (
    <Page
      title="PRO 2 LIGHTSPEED"
      back={{ to: '/devices', label: 'Back to Devices' }}
    >
      <Problems problems={problem ? [problem] : []} className="mb-5" />
      {view && !view.connected && (
        <EmptyState icon={Mouse} title="Mouse not found">
          Switch the mouse on or move it to wake it up. This page looks for it
          every few seconds.
        </EmptyState>
      )}
      {view?.connected && (
        <div className="max-w-225">
          <div className="card row mb-4">
            <div className="flex-1">
              <p className="lab">Set up the mouse with this app</p>
              <p className="small muted">
                The memory of the mouse stays as it is. The app sends these
                settings each time the mouse is switched on.
              </p>
            </div>
            <Switch
              label="Set up the mouse with this app"
              checked={settings !== null}
              onChange={(on) => (on ? start() : void change(null))}
            />
          </div>
          {settings && (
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
      )}
    </Page>
  );
}
