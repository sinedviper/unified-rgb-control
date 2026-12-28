import { Plus, SwatchBook } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { EmptyState } from '@/components/EmptyState';
import { ThemesError } from '@/components/LoadError';
import { Page } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { Problems } from '@/components/ui/message';
import { Switch } from '@/components/ui/switch';
import { choiceKey } from '@/features/fans/curves';
import { ThemeCard } from '@/features/profiles/ThemeCard';
import { NewTheme } from '@/features/profiles/ThemeDialogs';
import { getFans, setApplyOnStart, type FanProfile } from '@/services/backend';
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
  const [fans, setFans] = useState<FanProfile[]>([]);

  useEffect(() => {
    void load();
    getFans().then(
      (view) => setFans(view.profiles),
      (reason: unknown) => console.error(reason),
    );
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
      <ThemesError className="mb-5" />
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
      <ul className="tgrid">
        {data?.profiles.map((theme) => (
          <ThemeCard
            key={theme.id}
            theme={theme}
            active={theme.id === data.active}
            display={data.display}
            fans={
              fans.find((p) => choiceKey(p.choice) === choiceKey(theme.fans))
                ?.name ?? null
            }
          />
        ))}
      </ul>
    </Page>
  );
}
