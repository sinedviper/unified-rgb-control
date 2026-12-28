import { cn } from 'cn';
import {
  CircleCheck,
  Info,
  LoaderCircle,
  OctagonX,
  ShieldCheck,
  TriangleAlert,
  X,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { errorText, t } from '@/i18n';
import { Button } from './button';

const ICONS = {
  ok: CircleCheck,
  warn: TriangleAlert,
  info: Info,
  allow: ShieldCheck,
  busy: LoaderCircle,
};

/** Every kind has its own shape, so none depends on a color. */
export function Message({
  kind,
  title,
  children,
  action,
  className,
  onClose,
}: {
  kind: keyof typeof ICONS | 'error';
  title: ReactNode;
  children?: ReactNode;
  action?: ReactNode;
  className?: string;
  onClose?: () => void;
}) {
  const Icon = kind === 'error' ? null : ICONS[kind];
  return (
    <div
      role={kind === 'error' ? 'alert' : 'status'}
      className={cn('msg', kind, className)}
    >
      {Icon ? (
        <Icon className={cn(kind === 'busy' && 'spin')} aria-hidden />
      ) : (
        <span className="hz">
          <OctagonX aria-hidden />
        </span>
      )}
      <div className="min-w-0 flex-1">
        <p className="lab py-[3px] break-words">{title}</p>
        {children && <div className="muted mt-1 break-words">{children}</div>}
        {action && (
          <div className="mt-2.5 flex flex-wrap items-center gap-2">
            {action}
          </div>
        )}
      </div>
      {onClose && (
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t('Close message')}
          onClick={onClose}
        >
          <X />
        </Button>
      )}
    </div>
  );
}

/** What went wrong, or nothing. */
export function Problems({
  problems,
  className,
}: {
  problems: string[];
  className?: string;
}) {
  if (problems.length === 0) return null;
  const [first, ...rest] = problems;
  return (
    <Message kind="error" title={errorText(first)} className={className}>
      {rest.length > 0 &&
        rest.map((text) => <p key={text}>{errorText(text)}</p>)}
    </Message>
  );
}
