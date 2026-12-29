import {
  OctagonX,
  Plug,
  PlugZap,
  RefreshCw,
  ShieldAlert,
  type LucideIcon,
} from 'lucide-react';
import { useState } from 'react';
import { errorText, t, tName, type Text } from '@/i18n';
import { Button } from '@/components/ui/button';
import {
  restartDisplay,
  setMemoryAccess,
  type Integration,
  type IntegrationState,
} from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';

const STATES: Record<IntegrationState, { label: Text; icon: LucideIcon }> = {
  connected: { label: 'Connected', icon: PlugZap },
  disconnected: { label: 'Not connected', icon: Plug },
  needsAccess: { label: 'Needs permission', icon: ShieldAlert },
  error: { label: 'Error', icon: OctagonX },
};

export function needsAttention({ state }: Integration) {
  return state === 'error' || state === 'needsAccess';
}

export function IntegrationList({
  title,
  integrations,
}: {
  title: string;
  integrations: Integration[];
}) {
  if (integrations.length === 0) return null;
  return (
    <section>
      <h2 className="h2 mb-2.5">{title}</h2>
      <ul className="card rows">
        {integrations.map((integration) => (
          <Row key={integration.id} integration={integration} />
        ))}
      </ul>
    </section>
  );
}

function Row({
  integration: { id, name, state, message },
}: {
  integration: Integration;
}) {
  const refresh = useDeviceStore((store) => store.refresh);
  const [waiting, setWaiting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const { label, icon: Icon } = STATES[state];
  const allow = state === 'needsAccess';
  const isMemory = id === 'msi-memory';
  const isDisplay = id === 'ocypus-lcd' && state !== 'disconnected';

  async function run(action?: () => Promise<void>) {
    setWaiting(true);
    setError(null);
    try {
      await action?.();
    } catch (reason) {
      setError(String(reason));
    }
    await refresh();
    setWaiting(false);
  }

  return (
    <li className="row">
      <div className="min-w-0 flex-1">
        <p>{tName(name)}</p>
        {message && <p className="small muted">{errorText(message)}</p>}
        {error && (
          <p className="small" role="alert">
            {errorText(error)}
          </p>
        )}
      </div>
      {isMemory && (allow || state === 'connected') && (
        <Button
          variant={allow ? 'default' : 'ghost'}
          size="sm"
          disabled={waiting}
          onClick={() => void run(() => setMemoryAccess(allow))}
        >
          {allow ? t('Allow memory control') : t('Remove permission')}
        </Button>
      )}
      {isDisplay && (
        <Button
          variant="ghost"
          size="sm"
          disabled={waiting}
          onClick={() => void run(restartDisplay)}
        >
          {waiting ? t('Restarting…') : t('Restart the display')}
        </Button>
      )}
      {state === 'error' && (
        <Button
          variant="outline"
          size="sm"
          disabled={waiting}
          onClick={() => void run()}
        >
          <RefreshCw />
          {t('Try again')}
        </Button>
      )}
      <span className="small flex w-36.5 shrink-0 items-center gap-2">
        {state === 'error' ? (
          <span className="hz">
            <Icon aria-hidden />
          </span>
        ) : (
          <Icon className="ic" aria-hidden />
        )}
        {t(label)}
      </span>
    </li>
  );
}
