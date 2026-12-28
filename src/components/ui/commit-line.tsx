import { cn } from 'cn';
import { Check, CircleCheck, TriangleAlert, Zap } from 'lucide-react';
import type { ReactNode } from 'react';

/** What happened to a change, and what comes next. */
const MODES = {
  live: [
    Zap,
    'Changes apply at once',
    (name: string) => `and are saved in ${name}`,
  ],
  file: [
    Check,
    'Changes are saved',
    (name: string) => `in ${name}. Your PC changes when you apply it`,
  ],
  lights: [
    Zap,
    'Changes reach your devices at once',
    (name: string) => `and wait here until you save them to ${name}`,
  ],
  homeless: [
    Zap,
    'Changes reach your devices at once',
    () => 'but no theme is on to keep them',
  ],
  unsaved: [
    Zap,
    'On your devices now',
    (name: string) => `but not saved in ${name} yet`,
  ],
  wait: [TriangleAlert, 'Not in use yet', () => ''],
  saved: [CircleCheck, 'Saved', (name: string) => `in ${name}`],
} as const;

/** Says when a change takes effect, in the same words on every page. */
export function CommitLine({
  mode,
  name = '',
  note,
  bar,
  children,
}: {
  mode: keyof typeof MODES;
  /** The theme that keeps the change. */
  name?: string;
  /** Says more, for example what has to happen next. */
  note?: string;
  /** Below the page instead of in its header. */
  bar?: boolean;
  /** Buttons. */
  children?: ReactNode;
}) {
  const [Icon, start, rest] = MODES[mode];
  const text = rest(name);
  return (
    <div className={cn('commit min-w-0', bar && 'bar', children && 'open')}>
      <Icon className="ic" aria-hidden />
      <p className="small muted min-w-0 flex-1" role="status">
        <strong className="font-semibold text-foreground">{start}</strong>
        {text && ` ${text}`}.{note && ` ${note}.`}
      </p>
      {children}
    </div>
  );
}
