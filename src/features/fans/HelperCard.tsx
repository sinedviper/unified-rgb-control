import { ShieldCheck } from 'lucide-react';
import { Button } from '@/components/ui/button';
import type { FansView } from '@/services/backend';

const TEXTS = {
  missing: {
    title: 'Allow fan control',
    text: 'MSI Center only lets administrators change the fans and read their speeds. The app installs a small Windows service for this, which accepts nothing but safe fan curves. Windows asks for your permission once.',
    action: 'Allow fan control',
  },
  stopped: {
    title: 'The fan service does not answer',
    text: 'Installing it again usually helps. Windows asks for your permission.',
    action: 'Install again',
  },
  outdated: {
    title: 'The fan service has to be updated',
    text: 'Fan speeds and the temperature of the processor are only shown after that. Windows asks for your permission.',
    action: 'Update',
  },
};

export function HelperCard({
  state,
  busy,
  onInstall,
}: {
  state: FansView['helper'];
  busy: boolean;
  onInstall: () => void;
}) {
  if (state === 'ready' || state === 'unsupported') return null;
  const { title, text, action } = TEXTS[state];
  return (
    <section className="mb-6 flex flex-wrap items-center gap-4 rounded-xl border bg-card px-5 py-4 text-sm">
      <ShieldCheck className="size-6 shrink-0 text-primary" aria-hidden />
      <div className="min-w-64 flex-1">
        <h2 className="font-medium">{title}</h2>
        <p className="mt-1 text-muted-foreground">{text}</p>
      </div>
      <Button disabled={busy} onClick={onInstall}>
        {busy ? 'Working…' : action}
      </Button>
    </section>
  );
}
