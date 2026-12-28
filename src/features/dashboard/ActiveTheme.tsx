import { cn } from 'cn';
import { useEffect } from 'react';
import { Link } from 'react-router';
import { Button } from '@/components/ui/button';
import { Problems } from '@/components/ui/message';
import { DisplayPreview } from '@/features/display/DisplayPreview';
import { toHex } from '@/features/lighting/color';
import type { Profile, Readings } from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';

export function ActiveTheme({ readings }: { readings: Readings | null }) {
  const { data, problems, busy, load, apply } = useProfileStore();

  useEffect(() => {
    void load();
  }, [load]);

  if (!data) return null;
  const active = data.profiles.find((p) => p.id === data.active);

  return (
    <section>
      <div className="card grid gap-6 p-5 md:grid-cols-[17rem_1fr]">
        {active ? (
          <DisplayPreview
            key={active.id}
            profile={active}
            display={data.display}
            readings={readings}
          />
        ) : (
          <p className="flex items-center justify-center rounded-xl border border-dashed p-6 text-center text-sm text-muted-foreground">
            No theme is active. Choose one to apply it.
          </p>
        )}

        <div className="flex min-w-0 flex-col">
          {active && (
            <>
              <h3 className="truncate title">{active.name}</h3>
              <div className="mt-3 flex flex-wrap gap-2">
                <Button asChild variant="outline" size="sm">
                  <Link to={`/themes/${active.id}/lighting`}>Lighting</Link>
                </Button>
                <Button asChild variant="outline" size="sm">
                  <Link to={`/themes/${active.id}/display`}>Display</Link>
                </Button>
                <Button asChild variant="outline" size="sm">
                  <Link to={`/themes/${active.id}/windows`}>Windows</Link>
                </Button>
                <Button asChild variant="outline" size="sm">
                  <Link to={`/themes/${active.id}/fans`}>Fans</Link>
                </Button>
              </div>
            </>
          )}
          <h4 className={cn('text-sm text-muted-foreground', active && 'mt-6')}>
            Switch theme
          </h4>
          <ul className="mt-2 flex flex-wrap gap-2">
            {data.profiles.map((profile) => (
              <li key={profile.id} className="max-w-full">
                <button
                  type="button"
                  aria-pressed={profile.id === data.active}
                  disabled={busy !== null}
                  onClick={() => void apply(profile.id)}
                  className="flex max-w-full items-center gap-2.5 rounded-md border px-3 py-1.5 text-sm transition-colors hover:bg-accent disabled:cursor-default disabled:opacity-60 aria-pressed:border-foreground aria-pressed:bg-selected aria-pressed:font-semibold"
                >
                  <Colors colors={profile.colors} />
                  <span className="truncate">
                    {busy === profile.id ? 'Applying…' : profile.name}
                  </span>
                </button>
              </li>
            ))}
          </ul>
          {data.profiles.length === 0 && (
            <Button asChild size="sm" className="mt-2 self-start">
              <Link to="/themes">New theme</Link>
            </Button>
          )}
          <Problems problems={problems} className="mt-4" />
        </div>
      </div>
    </section>
  );
}

function Colors({ colors }: { colors: Profile['colors'] }) {
  return (
    <span
      className="flex h-4 w-6 shrink-0 overflow-hidden rounded-sm border"
      aria-hidden
    >
      {colors.map((color) => (
        <span
          key={toHex(color)}
          className="flex-1"
          style={{ backgroundColor: toHex(color) }}
        />
      ))}
    </span>
  );
}
