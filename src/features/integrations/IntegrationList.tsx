import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { setMemoryAccess, type IntegrationState } from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';

const STATE_LABELS: Record<IntegrationState, string> = {
  connected: 'Connected',
  disconnected: 'Not connected',
  needsAccess: 'Needs permission',
  error: 'Error',
};

export function IntegrationList() {
  const integrations = useDeviceStore((state) => state.integrations);

  if (integrations.length === 0) return null;

  return (
    <section className="mt-10">
      <h2 className="text-sm font-medium">Integrations</h2>
      <ul className="mt-3 divide-y rounded-xl border bg-card">
        {integrations.map(({ id, name, state, message }) => (
          <li
            key={id}
            className="flex items-center justify-between gap-4 px-5 py-3.5 text-sm"
          >
            <div>
              <p>{name}</p>
              {message && (
                <p className="mt-1 text-muted-foreground">{message}</p>
              )}
              {id === 'msi-memory' && <MemoryAccess state={state} />}
            </div>
            <span className="shrink-0 text-muted-foreground">
              {STATE_LABELS[state]}
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}

function MemoryAccess({ state }: { state: IntegrationState }) {
  const refresh = useDeviceStore((store) => store.refresh);
  const [waiting, setWaiting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  if (state !== 'needsAccess' && state !== 'connected') return null;
  const allow = state === 'needsAccess';

  async function change() {
    setWaiting(true);
    setError(null);
    try {
      await setMemoryAccess(allow);
    } catch (reason) {
      setError(String(reason));
    }
    await refresh();
    setWaiting(false);
  }

  return (
    <div className="mt-2 flex items-center gap-3">
      <Button
        variant={allow ? 'default' : 'outline'}
        size="sm"
        disabled={waiting}
        onClick={() => void change()}
      >
        {allow ? 'Allow memory control' : 'Remove permission'}
      </Button>
      {error && <span role="alert">{error}</span>}
    </div>
  );
}
