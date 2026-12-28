import { Plus, Save, Undo2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { CommitLine } from '@/components/ui/commit-line';
import { useDeviceStore } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';
import { NewTheme } from './ThemeDialogs';

/** Lets the user keep the current lights in the active theme, or undo them. */
export function SaveToTheme() {
  const { data, busy, saveLights, undoLights } = useProfileStore();
  const unsaved = useDeviceStore((state) => state.unsavedLights);
  const [saved, setSaved] = useState(false);
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    if (!saved) return;
    const timer = window.setTimeout(() => setSaved(false), 2500);
    return () => window.clearTimeout(timer);
  }, [saved]);

  const theme = data?.profiles.find((p) => p.id === data.active);
  if (!theme) {
    return (
      <CommitLine bar mode="homeless">
        <Button disabled={busy !== null} onClick={() => setCreating(true)}>
          <Plus />
          {t('New theme')}
        </Button>
        {creating && <NewTheme onClose={() => setCreating(false)} />}
      </CommitLine>
    );
  }
  if (!unsaved) {
    return (
      <CommitLine bar mode={saved ? 'saved' : 'lights'} name={theme.name} />
    );
  }
  return (
    <CommitLine bar mode="unsaved" name={theme.name}>
      <Button
        variant="ghost"
        disabled={busy !== null}
        onClick={() => void undoLights(theme.id)}
      >
        <Undo2 />
        {t('Undo changes')}
      </Button>
      <Button
        disabled={busy !== null}
        onClick={async () => setSaved(await saveLights(theme.id))}
      >
        <Save />
        {t('Save to theme')}
      </Button>
    </CommitLine>
  );
}
