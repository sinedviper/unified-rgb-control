import { useState } from 'react';
import { Button } from '@/components/ui/button';
import {
  chooseBackup,
  exportBackup,
  importBackup,
  type BackupSummary,
} from '@/services/backend';
import { usePaletteStore } from '@/stores/paletteStore';
import { useProfileStore } from '@/stores/profileStore';

/** `onImported` is called when other settings may have changed. */
export function BackupSettings({ onImported }: { onImported: () => void }) {
  const { colors, replace } = usePaletteStore();
  const { data, load, apply, busy: applying } = useProfileStore();
  const [busy, setBusy] = useState(false);
  const [chosen, setChosen] = useState<BackupSummary | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [problems, setProblems] = useState<string[]>([]);
  const [imported, setImported] = useState(false);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setMessage(null);
    setProblems([]);
    setImported(false);
    try {
      await action();
    } catch (reason) {
      setProblems([String(reason)]);
    }
    setBusy(false);
  }

  const save = () =>
    run(async () => {
      setChosen(null);
      const path = await exportBackup(colors);
      if (path) setMessage(`Saved as ${path}.`);
    });

  const choose = () => run(async () => setChosen(await chooseBackup()));

  const restore = ({ path }: BackupSummary) =>
    run(async () => {
      const result = await importBackup(path, colors);
      replace(result.palette);
      setChosen(null);
      setProblems(result.problems);
      setMessage(`Imported. Your previous settings are in ${result.previous}.`);
      setImported(true);
      await load();
      onImported();
    });

  const active = data?.profiles.find(({ id }) => id === data.active);

  return (
    <section className="mt-6 rounded-xl border bg-card px-5 py-4 text-sm">
      <h2 className="font-medium">Backup</h2>
      <p className="mt-1 text-muted-foreground">
        One file with all profiles, pictures, wallpapers, your palette, these
        settings and the LED counts of your fan headers. Before you reinstall
        Windows, keep it on another drive or a USB stick.
      </p>
      <div className="mt-3 flex gap-2">
        <Button size="sm" disabled={busy} onClick={() => void save()}>
          Export
        </Button>
        <Button
          size="sm"
          variant="outline"
          disabled={busy}
          onClick={() => void choose()}
        >
          Import
        </Button>
      </div>

      {chosen && (
        <div className="mt-4 rounded-md border px-4 py-3">
          <p>
            {count(chosen.profiles.length, 'profile')}
            {chosen.profiles.length > 0 &&
              ` (${chosen.profiles.join(', ')})`},{' '}
            {count(chosen.pictures, 'picture')},{' '}
            {count(chosen.colors, 'palette color')}.
          </p>
          <p className="mt-1 text-muted-foreground">
            This replaces your current profiles, palette and settings. Your
            saved wallpapers stay.
          </p>
          <div className="mt-3 flex gap-2">
            <Button
              size="sm"
              disabled={busy}
              onClick={() => void restore(chosen)}
            >
              Replace and import
            </Button>
            <Button
              size="sm"
              variant="ghost"
              disabled={busy}
              onClick={() => setChosen(null)}
            >
              Cancel
            </Button>
          </div>
        </div>
      )}

      {message && (
        <p role="status" className="mt-3 break-words">
          {message}
        </p>
      )}
      {problems.length > 0 && (
        <ul role="alert" className="mt-3 text-destructive">
          {problems.map((problem) => (
            <li key={problem}>{problem}</li>
          ))}
        </ul>
      )}
      {imported && active && (
        <Button
          size="sm"
          className="mt-3"
          disabled={busy || applying !== null}
          onClick={() => void apply(active.id)}
        >
          Apply profile {active.name}
        </Button>
      )}
    </section>
  );
}

function count(number: number, what: string) {
  return `${number} ${what}${number === 1 ? '' : 's'}`;
}
