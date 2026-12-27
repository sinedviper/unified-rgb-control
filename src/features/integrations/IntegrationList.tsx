import type { IntegrationState } from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';

const STATE_LABELS: Record<IntegrationState, string> = {
  notImplemented: 'Not implemented',
  connected: 'Connected',
  disconnected: 'Not connected',
  error: 'Error',
};

export function IntegrationList() {
  const integrations = useDeviceStore((state) => state.integrations);

  if (integrations.length === 0) return null;

  return (
    <section className="mt-10">
      <h2 className="text-sm font-medium">Integrations</h2>
      <ul className="mt-3 divide-y rounded-xl border bg-card">
        {integrations.map(({ id, name, state }) => (
          <li
            key={id}
            className="flex items-center justify-between gap-4 px-5 py-3.5 text-sm"
          >
            <span>{name}</span>
            <span className="text-muted-foreground">{STATE_LABELS[state]}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
