import {
  Check,
  Crop,
  ImagePlus,
  Pencil,
  RefreshCw,
  Trash2,
  X,
} from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { toHex } from '@/features/lighting/color';
import {
  chooseProfilePicture,
  deleteProfile,
  removeProfilePicture,
  renameProfile,
  updateProfileLighting,
  type DisplaySize,
  type Profile,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { CropDialog } from './CropDialog';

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
  const [cropping, setCropping] = useState(false);
  const { id, name, picture, animated } = profile;
  const disabled = busy !== null;

  async function choosePicture() {
    let chosen = false;
    const worked = await run(id, async () => {
      chosen = await chooseProfilePicture(id);
    });
    if (worked && chosen) setCropping(true);
  }

  return (
    <li className="flex flex-col overflow-hidden rounded-xl border bg-card">
      {cropping && (
        <CropDialog id={id} name={name} onClose={() => setCropping(false)} />
      )}
      <div
        className="relative bg-background"
        style={{ aspectRatio: `${display.width} / ${display.height}` }}
      >
        {picture ? (
          <>
            <img
              src={picture}
              alt={`Display picture of ${name}`}
              className="size-full object-cover"
            />
            {animated && (
              <span className="absolute bottom-2 left-2 rounded-md bg-background/80 px-2 py-0.5 text-xs">
                Animated
              </span>
            )}
            <Button
              variant="secondary"
              size="icon-sm"
              className="absolute top-2 right-2"
              aria-label={`Remove picture from ${name}`}
              title="Remove picture"
              disabled={disabled}
              onClick={() => void run(id, () => removeProfilePicture(id))}
            >
              <X />
            </Button>
          </>
        ) : (
          <button
            type="button"
            disabled={disabled}
            onClick={() => void choosePicture()}
            className="flex size-full cursor-pointer flex-col items-center justify-center gap-2 text-sm text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
          >
            <ImagePlus className="size-6" strokeWidth={1.5} aria-hidden />
            Add display picture
          </button>
        )}
      </div>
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
            <span className="truncate">{name}</span>
            {active && (
              <span className="flex items-center gap-1 font-normal text-primary">
                <Check className="size-4" aria-hidden />
                Active
              </span>
            )}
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
          <div className="mt-auto flex items-center gap-1">
            <Button
              size="sm"
              className="mr-auto"
              disabled={disabled}
              onClick={() => void apply(id)}
            >
              {busy === id ? 'Working…' : 'Apply'}
            </Button>
            {picture && (
              <>
                <IconAction
                  label="Choose visible area"
                  onClick={() => setCropping(true)}
                >
                  <Crop />
                </IconAction>
                <IconAction
                  label="Change picture"
                  onClick={() => void choosePicture()}
                >
                  <ImagePlus />
                </IconAction>
              </>
            )}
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
