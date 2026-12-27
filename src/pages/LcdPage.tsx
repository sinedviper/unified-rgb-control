import { useEffect } from 'react';
import { useSearchParams } from 'react-router';
import { PageHeader } from '@/components/PageHeader';
import { DisplayEditor } from '@/features/display/DisplayEditor';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

export function LcdPage() {
  const lcd = useDeviceStore((state) =>
    state.integrations.find((i) => i.id === 'ocypus-lcd'),
  );
  const { data, problems, load } = useProfileStore();
  const [params, setParams] = useSearchParams();

  useEffect(() => {
    void load();
  }, [load]);

  const wanted = Number(params.get('profile')) || data?.active;
  const profile =
    data?.profiles.find((p) => p.id === wanted) ?? data?.profiles[0];
  const messages = lcd?.message ? [...problems, lcd.message] : problems;

  return (
    <>
      <PageHeader
        title="LCD Display"
        description="Put text and system readings over a picture. Every profile has its own display."
      />

      {messages.length > 0 && (
        <ul
          role="alert"
          className="mb-6 rounded-xl border border-destructive/50 px-4 py-3 text-sm"
        >
          {messages.map((message) => (
            <li key={message}>{message}</li>
          ))}
        </ul>
      )}

      {data && profile && (
        <>
          <label className="mb-5 flex items-center gap-3 text-sm">
            Profile
            <select
              value={profile.id}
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
          <DisplayEditor
            key={profile.id}
            profile={profile}
            active={profile.id === data.active}
            display={data.display}
          />
        </>
      )}
      {data && !profile && (
        <p className="text-sm text-muted-foreground">
          Create a profile first. It stores what the display shows.
        </p>
      )}
    </>
  );
}
