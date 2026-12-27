import { Check, ImagePlus, Pencil, RefreshCw, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { Button } from '@/components/ui/button';
import { toHex } from '@/features/lighting/color';
import {
  deleteProfile,
  renameProfile,
  updateProfileLighting,
  type DisplaySize,
  type Profile,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';

export function ProfileCard({
  profile,
  active,
  display,
}: {
  profile: Profile;
  active: boolean;
  display: DisplaySize;
}) {
  const { apply, run, busy } = useProfileStore();
  const [newName, setNewName] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const navigate = useNavigate();
  const editor = `/lcd?profile=${profile.id}`;
  const { id, name, picture, animated } = profile;
  const disabled = busy !== null;

  async function editColors() {
    // Colors are chosen on the devices themselves, so show this profile there.
    if (!active) await apply(id);
    void navigate('/lighting');
  }

  return (
    <li className="flex flex-col overflow-hidden rounded-xl border bg-card">
      <Link
        to={editor}
        aria-label={`Edit the display of ${name}`}
        className="relative flex flex-col items-center justify-center gap-2 bg-background text-sm text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
        style={{ aspectRatio: `${display.width} / ${display.height}` }}
      >
        {picture ? (
          <img src={picture} alt="" className="size-full object-cover" />
        ) : (
          <>
            <ImagePlus className="size-6" strokeWidth={1.5} aria-hidden />
            Design the display
          </>
        )}
        {animated && (
          <span className="absolute bottom-2 left-2 rounded-md bg-background/80 px-2 py-0.5 text-xs text-foreground">
            Animated
          </span>
        )}
      </Link>
      <div className="flex h-2" aria-hidden>
        {profile.colors.map((color) => (
          <span
            key={toHex(color)}
            className="flex-1"
            style={{ backgroundColor: toHex(color) }}
          />
        ))}
      </div>

      <div className="flex flex-1 flex-col gap-4 p-4">
        {newName === null ? (
          <h2 className="flex h-8 items-center gap-2 text-sm font-medium">
            <span className="truncate" title={name}>
              {name}
            </span>
            {active && (
              <span className="flex items-center gap-1 font-normal text-primary">
                <Check className="size-4" aria-hidden />
                Active
              </span>
            )}
            <span className="-mr-2 ml-auto flex shrink-0">
              <IconAction
                label="Replace colors with current lighting"
                onClick={() => void run(id, () => updateProfileLighting(id))}
              >
                <RefreshCw />
              </IconAction>
              <IconAction label="Rename" onClick={() => setNewName(name)}>
                <Pencil />
              </IconAction>
              <IconAction label="Delete" onClick={() => setConfirmDelete(true)}>
                <Trash2 />
              </IconAction>
            </span>
          </h2>
        ) : (
          <form
            className="flex gap-2"
            onSubmit={async (event) => {
              event.preventDefault();
              if (await run(id, () => renameProfile(id, newName))) {
                setNewName(null);
              }
            }}
          >
            <input
              autoFocus
              aria-label="Profile name"
              maxLength={40}
              value={newName}
              onChange={(event) => setNewName(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === 'Escape') setNewName(null);
              }}
              className="h-8 min-w-0 flex-1 rounded-md border bg-background px-2 text-sm outline-none focus-visible:border-ring"
            />
            <Button size="sm" type="submit" disabled={disabled}>
              Save
            </Button>
          </form>
        )}

        {profile.effects.length > 0 && (
          <p className="-mt-2 text-sm text-muted-foreground">
            {profile.effects.join(', ')}
          </p>
        )}

        {confirmDelete ? (
          <div className="mt-auto flex items-center gap-2">
            <span className="flex-1 text-sm">Delete this profile?</span>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => setConfirmDelete(false)}
            >
              Cancel
            </Button>
            <Button
              variant="destructive"
              size="sm"
              disabled={disabled}
              onClick={() => void run(id, () => deleteProfile(id))}
            >
              Delete
            </Button>
          </div>
        ) : (
          <div className="mt-auto space-y-3">
            <Button
              size="sm"
              className="w-full"
              disabled={disabled}
              onClick={() => void apply(id)}
            >
              {busy === id ? 'Working…' : 'Apply'}
            </Button>
            <div className="flex items-center gap-1 text-sm [&_[data-slot=button]]:px-2.5">
              <span className="mr-auto text-muted-foreground">Edit</span>
              <Button
                variant="outline"
                size="sm"
                disabled={disabled}
                onClick={() => void editColors()}
              >
                Colors
              </Button>
              <Button asChild variant="outline" size="sm">
                <Link to={editor}>Display</Link>
              </Button>
              <Button asChild variant="outline" size="sm">
                <Link to={`/windows?profile=${id}`}>Windows</Link>
              </Button>
            </div>
          </div>
        )}
      </div>
    </li>
  );
}

function IconAction({
  label,
  onClick,
  children,
}: {
  label: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  const busy = useProfileStore((state) => state.busy);
  return (
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label={label}
      title={label}
      disabled={busy !== null}
      onClick={onClick}
    >
      {children}
    </Button>
  );
}
