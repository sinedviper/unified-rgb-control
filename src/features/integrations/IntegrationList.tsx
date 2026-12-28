import {
  OctagonX,
  Plug,
  PlugZap,
  RefreshCw,
  ShieldAlert,
  type LucideIcon,
} from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import {
  setMemoryAccess,
  type Integration,
  type IntegrationState,
} from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';

const STATES: Record<IntegrationState, { label: string; icon: LucideIcon }> = {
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
        <p>{name}</p>
        {message && <p className="small muted">{message}</p>}
        {error && (
          <p className="small" role="alert">
            {error}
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
          {allow ? 'Allow memory control' : 'Remove permission'}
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
          Try again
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
        {label}
      </span>
    </li>
  );
}
