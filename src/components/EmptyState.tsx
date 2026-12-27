import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

interface EmptyStateProps {
  icon: LucideIcon;
  title: string;
  children: ReactNode;
  action?: ReactNode;
}

export function EmptyState({
  icon: Icon,
  title,
  children,
  action,
}: EmptyStateProps) {
  return (
    <section className="flex flex-col items-center rounded-xl border border-dashed px-6 py-16 text-center">
      <Icon
        className="size-8 text-muted-foreground"
        strokeWidth={1.5}
        aria-hidden
      />
      <h2 className="mt-4 text-base font-medium">{title}</h2>
      <div className="mt-1.5 max-w-md text-sm leading-relaxed text-muted-foreground">
        {children}
      </div>
      {action && <div className="mt-5">{action}</div>}
    </section>
  );
}
