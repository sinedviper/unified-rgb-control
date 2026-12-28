import type { ReactNode } from 'react';

/** One row of settings. The controls inside need names of their own. */
export function Setting({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  return (
    <div className="set">
      <span className="lab" aria-hidden>
        {label}
      </span>
      <div className="flex min-w-0 flex-wrap items-center gap-2">
        {children}
      </div>
    </div>
  );
}
