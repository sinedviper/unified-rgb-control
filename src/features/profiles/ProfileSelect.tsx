import { useSearchParams } from 'react-router';
import type { Profile, Profiles } from '@/services/backend';

/** The profile in the address, otherwise the active one. */
export function useSelectedProfile(data: Profiles | null): Profile | undefined {
  const [params] = useSearchParams();
  const wanted = Number(params.get('profile')) || data?.active;
  return data?.profiles.find((p) => p.id === wanted) ?? data?.profiles[0];
}

export function ProfileSelect({
  data,
  selected,
}: {
  data: Profiles;
  selected: number;
}) {
  const [, setParams] = useSearchParams();
  return (
    <label className="mb-5 flex items-center gap-3 text-sm">
      Profile
      <select
        value={selected}
        onChange={(event) =>
          setParams({ profile: event.target.value }, { replace: true })
        }
        className="h-9 w-64 rounded-md border bg-card px-3 outline-none focus-visible:border-ring"
      >
        {data.profiles.map(({ id, name }) => (
          <option key={id} value={id}>
            {name}
            {id === data.active ? ' (active)' : ''}
          </option>
        ))}
      </select>
    </label>
  );
}
