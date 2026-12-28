import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

export function EmptyState({
  icon: Icon,
  title,
  children,
  action,
}: {
  icon: LucideIcon;
  title: string;
  children: ReactNode;
  action?: ReactNode;
}) {
  return (
    <section className="empty">
      <Icon aria-hidden />
      <h2 className="h2">{title}</h2>
      <div className="muted">{children}</div>
      {action}
    </section>
  );
}
