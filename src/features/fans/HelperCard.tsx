import { Button } from '@/components/ui/button';
import { Message } from '@/components/ui/message';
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
    <Message
      kind="allow"
      title={title}
      className="mb-5"
      action={
        <Button disabled={busy} onClick={onInstall}>
          {busy ? 'Working…' : action}
        </Button>
      }
    >
      {text}
    </Message>
  );
}
