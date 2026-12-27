import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { Button } from '@/components/ui/button';
import { updateProfileLighting } from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';

/** Lets the user keep the current lighting in the active profile. */
export function SaveToProfile() {
  const { data, problems, busy, load, run } = useProfileStore();
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    if (!saved) return;
    const timer = window.setTimeout(() => setSaved(false), 2500);
    return () => window.clearTimeout(timer);
  }, [saved]);

  const profile = data?.profiles.find((p) => p.id === data.active);
  if (!data) return null;

  return (
    <div className="mb-6 rounded-xl border bg-card px-5 py-3.5 text-sm">
      <div className="flex items-center justify-between gap-4">
        {profile ? (
          <>
            <p>
              Active profile: <strong>{profile.name}</strong>
              <span className="mt-0.5 block text-muted-foreground">
                Save your changes to keep these colors and effects in it.
              </span>
            </p>
            <Button
              size="sm"
              disabled={busy !== null}
              onClick={async () => {
                const { id } = profile;
                setSaved(await run(id, () => updateProfileLighting(id)));
              }}
            >
              {saved ? 'Saved' : 'Save to profile'}
            </Button>
          </>
        ) : (
          <>
            <p className="text-muted-foreground">
              No profile is active, so these colors are not kept in one.
            </p>
            <Button asChild variant="outline" size="sm">
              <Link to="/profiles">Open profiles</Link>
            </Button>
          </>
        )}
      </div>
      {problems.length > 0 && (
        <ul role="alert" className="mt-2 text-destructive">
          {problems.map((problem) => (
            <li key={problem}>{problem}</li>
          ))}
        </ul>
      )}
    </div>
  );
}
