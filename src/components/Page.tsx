import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { Button } from './ui/button';

export function Page({
  title,
  back,
  actions,
  children,
}: {
  title: string;
  /** The page this one was opened from. */
  back?: { to: string; label: string };
  actions?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className="scroll">
      <header className="head">
        {back && <BackButton {...back} />}
        <h1 className="title min-w-0 flex-1 truncate">{title}</h1>
        {actions}
      </header>
      {children}
    </div>
  );
}

export function BackButton({ to, label }: { to: string; label: string }) {
  return (
    <Button asChild variant="ghost" size="icon">
      <Link to={to} aria-label={label} title={label}>
        <ArrowLeft />
      </Link>
    </Button>
  );
}
