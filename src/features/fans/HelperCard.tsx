import { t, type Text } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Message } from '@/components/ui/message';
import type { FansView } from '@/services/backend';

const TEXTS: Record<
  'missing' | 'stopped' | 'outdated',
  Record<'title' | 'text' | 'action', Text>
> = {
  missing: {
    title: 'Allow fan control',
    text: '{program} only lets administrators change the fans and read their speeds. The app installs a small Windows service for this, which accepts nothing but safe fan curves. Windows asks for your permission once.',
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
  program,
  busy,
  onInstall,
}: {
  state: FansView['helper'];
  program: string;
  busy: boolean;
  onInstall: () => void;
}) {
  if (state === 'ready' || state === 'unsupported') return null;
  const { title, text, action } = TEXTS[state];
  return (
    <Message
      kind="allow"
      title={t(title)}
      action={
        <Button disabled={busy} onClick={onInstall}>
          {busy ? t('Working…') : t(action)}
        </Button>
      }
    >
      {t(text, { program })}
    </Message>
  );
}
