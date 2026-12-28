import { Check } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { Problems } from '@/components/ui/message';
import {
  getFans,
  setProfileFans,
  type FanCurve,
  type FansView,
  type Profile,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { choiceKey } from './curves';

/** Lets a theme bring a fan profile along. */
export function ThemeFans({ theme }: { theme: Profile }) {
  const { busy, run } = useProfileStore();
  const [view, setView] = useState<FansView | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let ignore = false;
    getFans().then(
      (loaded) => !ignore && setView(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, []);

  if (error) return <Problems problems={[error]} />;
  if (!view) return null;
  if (view.helper === 'unsupported') {
    return (
      <p className="muted">
        Fans can only be controlled on the motherboard MSI PRO B850M-A WIFI PZ.
      </p>
    );
  }

  const options = [
    { choice: null, name: 'Do not change the fans', curves: null },
    ...view.profiles,
  ];
  return (
    <div className="flex max-w-215 flex-col gap-4">
      <p>
        Choose the fan profile that {theme.name} turns on when you apply it.
      </p>
      <div
        role="radiogroup"
        aria-label="Fan profile of this theme"
        className="card rows"
      >
        {options.map(({ choice, name, curves }) => {
          const chosen = choiceKey(choice) === choiceKey(theme.fans);
          return (
            <button
              key={choiceKey(choice)}
              type="button"
              role="radio"
              aria-checked={chosen}
              disabled={busy !== null}
              className="fan"
              onClick={() =>
                void run(theme.id, () => setProfileFans(theme.id, choice))
              }
            >
              {chosen ? <Check className="ic" aria-hidden /> : <span />}
              <span className={chosen ? 'lab truncate' : 'truncate'}>
                {name}
              </span>
              {curves ? (
                <span className="grid grid-cols-5 gap-3">
                  {curves.map((curve, index) => (
                    <Spark key={index} curve={curve} />
                  ))}
                </span>
              ) : (
                <span className="small muted">The profile in use stays.</span>
              )}
            </button>
          );
        })}
      </div>
      <p className="small muted">
        The five lines are {view.fans.map(({ name }) => name).join(', ')}.
        Change the curves on the{' '}
        <Link to="/fans" className="text-foreground underline">
          Fans page
        </Link>
        .
      </p>
    </div>
  );
}

function Spark({ curve }: { curve: FanCurve }) {
  const points = [
    { temperature: 0, speed: curve[0].speed },
    ...curve,
    { temperature: 100, speed: curve[curve.length - 1].speed },
  ];
  return (
    <svg
      viewBox="0 0 100 100"
      preserveAspectRatio="none"
      className="h-6.5 w-full"
      aria-hidden
    >
      <polyline
        points={points
          .map(
            ({ temperature, speed }) => `${temperature},${98 - speed * 0.96}`,
          )
          .join(' ')}
        fill="none"
        stroke="var(--foreground)"
        strokeWidth="1.5"
        vectorEffect="non-scaling-stroke"
      />
    </svg>
  );
}
