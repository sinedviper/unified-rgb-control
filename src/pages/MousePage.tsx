import { Mouse } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';
import { PageHeader } from '@/components/PageHeader';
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
    <>
      <PageHeader
        title="Mouse"
        description="DPI and extra buttons of the Logitech PRO 2 LIGHTSPEED."
      />
      {problem && (
        <p
          role="alert"
          className="mb-6 rounded-xl border border-destructive/50 px-4 py-3 text-sm"
        >
          {problem}
        </p>
      )}
      {view && !view.connected && (
        <EmptyState icon={Mouse} title="Mouse not found">
          Switch the mouse on or move it to wake it up. This page looks for it
          every few seconds.
        </EmptyState>
      )}
      {view?.connected && (
        <>
          <label className="mb-6 flex cursor-pointer items-center justify-between gap-4 rounded-xl border bg-card px-5 py-3.5 text-sm">
            <span>
              Set up the mouse with this app
              <span className="mt-1 block text-muted-foreground">
                The memory of the mouse stays as it is. The app sends these
                settings each time the mouse is switched on.
              </span>
            </span>
            <input
              type="checkbox"
              className="size-4 accent-primary"
              checked={settings !== null}
              onChange={(event) =>
                event.target.checked ? start() : void change(null)
              }
            />
          </label>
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
        </>
      )}
    </>
  );
}
