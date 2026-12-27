import { setProfileFans, type FanProfile } from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { choiceKey } from './curves';

/** Lets each theme bring a fan profile along. */
export function ThemeFans({ profiles }: { profiles: FanProfile[] }) {
  const { data, busy, run } = useProfileStore();
  if (!data?.profiles.length) return null;
  return (
    <section className="mt-8">
      <h2 className="text-sm font-medium">Themes</h2>
      <p className="mt-1 text-sm text-muted-foreground">
        A theme can switch the fans too when you apply it.
      </p>
      <ul className="mt-3 divide-y rounded-xl border bg-card text-sm">
        {data.profiles.map(({ id, name, fans }) => (
          <li key={id}>
            <label className="flex items-center justify-between gap-4 px-5 py-3">
              <span className="truncate">{name}</span>
              <select
                value={choiceKey(fans)}
                disabled={busy !== null}
                onChange={(event) => {
                  const key = event.target.value;
                  const profile = profiles.find(
                    ({ choice }) => choiceKey(choice) === key,
                  );
                  void run(id, () =>
                    setProfileFans(id, profile?.choice ?? null),
                  );
                }}
                className="h-9 w-56 rounded-md border bg-background px-3 outline-none focus-visible:border-ring"
              >
                <option value="">Do not change the fans</option>
                {profiles.map(({ choice, name }) => (
                  <option key={choiceKey(choice)} value={choiceKey(choice)}>
                    {name}
                  </option>
                ))}
              </select>
            </label>
          </li>
        ))}
      </ul>
    </section>
  );
}
