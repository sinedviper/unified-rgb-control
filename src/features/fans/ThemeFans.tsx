import { Check } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { rich, t } from '@/i18n';
import { LoadError } from '@/components/LoadError';
import {
  getFans,
  setProfileFans,
  type FansView,
  type Profile,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { choiceKey, profileName } from './curves';
import { Spark } from './Spark';

/** Lets a theme bring a fan profile along. */
export function ThemeFans({ theme }: { theme: Profile }) {
  const { busy, run } = useProfileStore();
  const [view, setView] = useState<FansView | null>(null);
  const [error, setError] = useState<string | null>(null);

  /** Counts up to read again. */
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let ignore = false;
    getFans().then(
      (loaded) => !ignore && setView(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, [attempt]);

  if (error) {
    return (
      <LoadError
        title={t('Could not read the fan profiles')}
        error={error}
        onRetry={() => {
          setError(null);
          setAttempt(attempt + 1);
        }}
      />
    );
  }
  if (!view) return null;
  if (view.helper === 'unsupported') {
    return (
      <p className="muted">
        {t(
          'Fans can only be controlled on the motherboard MSI PRO B850M-A WIFI PZ.',
        )}
      </p>
    );
  }

  const options = [
    { choice: null, name: t('Do not change the fans'), curves: null },
    ...view.profiles.map((profile) => ({
      ...profile,
      name: profileName(profile),
    })),
  ];
  return (
    <div className="flex max-w-215 flex-col gap-4">
      <p>
        {t('Choose the fan profile that {name} turns on when you apply it.', {
          name: theme.name,
        })}
      </p>
      <div
        role="radiogroup"
        aria-label={t('Fan profile of this theme')}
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
                <span className="small muted">
                  {t('The profile in use stays.')}
                </span>
              )}
            </button>
          );
        })}
      </div>
      <p className="small muted">
        {rich('The five lines are {names}. Change the curves on the {page}.', {
          names: view.fans.map(({ name }) => name).join(', '),
          page: (
            <Link key="page" to="/fans" className="text-foreground underline">
              {t('Fans page')}
            </Link>
          ),
        })}
      </p>
    </div>
  );
}
