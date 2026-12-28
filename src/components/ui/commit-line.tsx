import { cn } from 'cn';
import {
  Check,
  CircleCheck,
  TriangleAlert,
  Zap,
  type LucideIcon,
} from 'lucide-react';
import { t, type Text } from '@/i18n';
import type { ReactNode } from 'react';

/** What happened to a change, and what comes next. */
const MODES: Record<string, [LucideIcon, Text, Text | null]> = {
  live: [Zap, 'Changes apply at once', 'and are saved in {name}'],
  file: [
    Check,
    'Changes are saved',
    'in {name}. Your PC changes when you apply it',
  ],
  lights: [
    Zap,
    'Changes reach your devices at once',
    'and wait here until you save them to {name}',
  ],
  homeless: [
    Zap,
    'Changes reach your devices at once',
    'but no theme is on to keep them',
  ],
  unsaved: [Zap, 'On your devices now', 'but not saved in {name} yet'],
  wait: [TriangleAlert, 'Not in use yet', null],
  saved: [CircleCheck, 'Saved', 'in {name}'],
};

/** Says when a change takes effect, in the same words on every page. */
export function CommitLine({
  mode,
  name = '',
  note,
  bar,
  children,
}: {
  mode: 'live' | 'file' | 'lights' | 'homeless' | 'unsaved' | 'wait' | 'saved';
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
  const text = rest && t(rest, { name });
  return (
    <div className={cn('commit min-w-0', bar && 'bar', children && 'open')}>
      <Icon className="ic" aria-hidden />
      <p className="small muted min-w-0 flex-1" role="status">
        <strong className="font-semibold text-foreground">{t(start)}</strong>
        {text && ` ${text}`}.{note && ` ${note}.`}
      </p>
      {children}
    </div>
  );
}
