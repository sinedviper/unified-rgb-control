import { Monitor, RefreshCw, RotateCcw, Unplug } from 'lucide-react';
import { useState } from 'react';
import { errorText, t } from '@/i18n';
import { Button } from '@/components/ui/button';
import {
  reconnectDisplay,
  restartDisplay,
  type Integration,
} from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';

export const DISPLAY = 'ocypus-lcd';

/** The display of the cooler, and what helps when it stays black. */
export function DisplayCard({
  integration: { name, state },
}: {
  integration: Integration;
}) {
  const refresh = useDeviceStore((store) => store.refresh);
  const [doing, setDoing] = useState<'send' | 'restart' | null>(null);
  const [error, setError] = useState<string | null>(null);
  const isGone = state === 'disconnected';

  async function run(what: 'send' | 'restart', action: () => Promise<void>) {
    setDoing(what);
    setError(null);
    try {
      await action();
    } catch (reason) {
      setError(String(reason));
    }
    await refresh();
    setDoing(null);
  }

  return (
    <li className="card tile">
      <div className="flex items-start gap-3">
        <Monitor className="size-5.5 shrink-0 stroke-[1.75]" aria-hidden />
        <div className="min-w-0 flex-1">
          <h2 className="lab">{name}</h2>
          <p className="small muted">{t('Display of the cooler')}</p>
        </div>
        {isGone && (
          <span className="tag">
            <Unplug aria-hidden />
            {t('Not connected')}
          </span>
        )}
      </div>
      <p className="small muted">
        {isGone
          ? t(
              'Windows does not see the display. Check its USB cable, or switch the PC off at the power supply for 30 seconds.',
            )
          : t(
              'The display does not tell when it stays black. Then restart it. If that does not help, switch the PC off at the power supply for 30 seconds.',
            )}
      </p>
      {!isGone && (
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            disabled={doing !== null}
            onClick={() => void run('restart', restartDisplay)}
          >
            <RotateCcw />
            {doing === 'restart' ? t('Restarting…') : t('Restart the display')}
          </Button>
          <Button
            variant="ghost"
            disabled={doing !== null}
            title={t(
              'If the display shows its own picture instead of this one',
            )}
            onClick={() => void run('send', reconnectDisplay)}
          >
            <RefreshCw />
            {t('Send again')}
          </Button>
        </div>
      )}
      {error && (
        <p className="small" role="alert">
          {errorText(error)}
        </p>
      )}
    </li>
  );
}
