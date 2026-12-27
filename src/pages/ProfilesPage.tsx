import { useEffect, useState } from 'react';
import { PageHeader } from '@/components/PageHeader';
import { Button } from '@/components/ui/button';
import { ProfileCard } from '@/features/profiles/ProfileCard';
import { createProfile, setApplyOnStart } from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

export function ProfilesPage() {
  const { data, problems, busy, load, run } = useProfileStore();
  const lcdProblem = useDeviceStore(
    (state) =>
      state.integrations.find((i) => i.id === 'ocypus-lcd')?.message ?? null,
  );
  const [name, setName] = useState('');

  useEffect(() => {
    void load();
  }, [load]);

  const usesDisplay = data?.profiles.some(
    (p) => p.id === data.active && p.picture,
  );
  const messages =
    usesDisplay && lcdProblem ? [...problems, lcdProblem] : problems;

  return (
    <>
      <PageHeader
        title="Profiles"
        description="Themes with the colors of your devices, the display and the look of Windows."
      />

      <div className="mb-6 flex flex-wrap items-center justify-between gap-4">
        <form
          className="flex gap-2"
          onSubmit={async (event) => {
            event.preventDefault();
            if (await run('new', () => createProfile(name))) setName('');
          }}
        >
          <input
            aria-label="New profile name"
            placeholder="New profile name"
            maxLength={40}
            value={name}
            onChange={(event) => setName(event.target.value)}
            className="h-9 w-56 rounded-md border bg-card px-3 text-sm outline-none placeholder:text-muted-foreground focus-visible:border-ring"
          />
          <Button
            type="submit"
            variant="outline"
            disabled={busy !== null || name.trim() === ''}
          >
            Save current lighting
          </Button>
        </form>
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            className="size-4 accent-primary"
            checked={data?.applyOnStart ?? false}
            disabled={data === null || busy !== null}
            onChange={(event) => {
              const enabled = event.target.checked;
              void run('new', () => setApplyOnStart(enabled));
            }}
          />
          Apply the last profile when the app starts
        </label>
      </div>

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

      <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {data?.profiles.map((profile) => (
          <ProfileCard
            key={profile.id}
            profile={profile}
            active={profile.id === data.active}
            display={data.display}
          />
        ))}
      </ul>
    </>
  );
}
