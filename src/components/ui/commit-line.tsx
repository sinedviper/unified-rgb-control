import { Check, Zap } from 'lucide-react';

/** Says when a change takes effect, in the same words on every page. */
export function CommitLine({ live, name }: { live: boolean; name: string }) {
  const Icon = live ? Zap : Check;
  return (
    <p className="commit small min-w-0">
      <Icon className="ic" aria-hidden />
      <span className="muted">
        <strong className="font-semibold text-foreground">
          {live ? 'Changes apply at once' : 'Changes are saved'}
        </strong>{' '}
        {live
          ? `and are saved in ${name}.`
          : `in ${name}. Your PC changes when you apply it.`}
      </span>
    </p>
  );
}
