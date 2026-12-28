import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { Button } from '@/components/ui/button';
import { updateProfileLighting } from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';

/** Lets the user keep the current lighting in the active theme. */
export function SaveToTheme() {
  const { data, busy, run } = useProfileStore();
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    if (!saved) return;
    const timer = window.setTimeout(() => setSaved(false), 2500);
    return () => window.clearTimeout(timer);
  }, [saved]);

  const theme = data?.profiles.find((p) => p.id === data.active);

  return (
    <div className="card row mb-5">
      <p className="min-w-0 flex-1">
        <strong className="font-semibold">
          Changes reach your devices at once
        </strong>{' '}
        <span className="muted">
          {theme
            ? `and wait here until you save them to ${theme.name}.`
            : 'but no theme is active to keep them.'}
        </span>
      </p>
      {theme ? (
        <Button
          disabled={busy !== null}
          onClick={async () => {
            const { id } = theme;
            setSaved(await run(id, () => updateProfileLighting(id)));
          }}
        >
          {saved ? 'Saved' : 'Save to theme'}
        </Button>
      ) : (
        <Button asChild>
          <Link to="/themes">New theme</Link>
        </Button>
      )}
    </div>
  );
}
