import { Plus, SwatchBook } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { EmptyState } from '@/components/EmptyState';
import { Page } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { Field } from '@/components/ui/field';
import { Problems } from '@/components/ui/message';
import { Switch } from '@/components/ui/switch';
import { ProfileCard } from '@/features/profiles/ProfileCard';
import { createProfile, setApplyOnStart } from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

const AUTO_APPLY = 'Apply the last theme when the app starts';

export function ThemesPage() {
  const { data, problems, busy, load, run } = useProfileStore();
  const displayProblem = useDeviceStore(
    (state) =>
      state.integrations.find((i) => i.id === 'ocypus-lcd')?.message ?? null,
  );
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    void load();
  }, [load]);

  const usesDisplay = data?.profiles.some(
    (p) => p.id === data.active && p.picture,
  );

  return (
    <Page
      title="Themes"
      actions={
        <>
          <span className="small">{AUTO_APPLY}</span>
          <Switch
            label={AUTO_APPLY}
            checked={data?.applyOnStart ?? false}
            disabled={data === null || busy !== null}
            onChange={(enabled) =>
              void run('new', () => setApplyOnStart(enabled))
            }
          />
          <Button disabled={busy !== null} onClick={() => setCreating(true)}>
            <Plus />
            New from current lighting
          </Button>
        </>
      }
    >
      {creating && <NewTheme onClose={() => setCreating(false)} />}
      <Problems
        className="mb-5"
        problems={
          usesDisplay && displayProblem
            ? [...problems, displayProblem]
            : problems
        }
      />
      {data?.profiles.length === 0 && (
        <EmptyState
          icon={SwatchBook}
          title="No themes yet"
          action={
            <Button asChild variant="outline">
              <Link to="/themes/lights">Set lights</Link>
            </Button>
          }
        >
          Set the lights the way you like them, then press “New from current
          lighting”.
        </EmptyState>
      )}
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(310px,1fr))] gap-5">
        {data?.profiles.map((profile) => (
          <ProfileCard
            key={profile.id}
            profile={profile}
            active={profile.id === data.active}
            display={data.display}
          />
        ))}
      </ul>
    </Page>
  );
}

function NewTheme({ onClose }: { onClose: () => void }) {
  const { busy, run } = useProfileStore();
  const navigate = useNavigate();
  const [name, setName] = useState('');
  const disabled = busy !== null || name.trim() === '';

  async function create() {
    if (disabled) return;
    const worked = await run('new', () => createProfile(name));
    onClose();
    const { data } = useProfileStore.getState();
    // A new theme is active, because the devices show its lights.
    if (worked && data?.active) void navigate(`/themes/${data.active}/display`);
  }

  return (
    <Dialog
      title="New theme"
      onClose={onClose}
      footer={
        <>
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button disabled={disabled} onClick={() => void create()}>
            Create theme
          </Button>
        </>
      }
    >
      <Field
        label="Name"
        placeholder="Name"
        data-first
        maxLength={40}
        value={name}
        onChange={(event) => setName(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Enter') void create();
        }}
      />
      <p className="muted">
        It starts with the lights you have on now. Add a display picture and a
        Windows look next.
      </p>
    </Dialog>
  );
}
