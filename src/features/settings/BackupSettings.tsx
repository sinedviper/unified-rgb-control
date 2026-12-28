import { Download, Upload } from 'lucide-react';
import { useState } from 'react';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { Message, Problems } from '@/components/ui/message';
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
      if (path) setMessage(t('Saved as {path}.', { path }));
    });

  const choose = () => run(async () => setChosen(await chooseBackup()));

  const restore = ({ path }: BackupSummary) =>
    run(async () => {
      const result = await importBackup(path, colors);
      replace(result.palette);
      setChosen(null);
      setProblems(result.problems);
      setMessage(
        t('Your previous settings are in {previous}.', {
          previous: result.previous,
        }),
      );
      setImported(true);
      await load();
      onImported();
    });

  const active = data?.profiles.find(({ id }) => id === data.active);

  return (
    <>
      <section className="card row">
        <div className="min-w-0 flex-1">
          <h2 className="lab">{t('Backup')}</h2>
          <p className="small muted">
            {t(
              'One file with all themes, pictures, wallpapers, your palette, these settings and the LED counts. Keep it on another drive before you reinstall Windows.',
            )}
          </p>
        </div>
        <Button variant="outline" disabled={busy} onClick={() => void save()}>
          <Download />
          {t('Export')}
        </Button>
        <Button variant="outline" disabled={busy} onClick={() => void choose()}>
          <Upload />
          {t('Import')}
        </Button>
      </section>

      {message && (
        <Message
          kind="ok"
          title={imported ? t('Backup imported') : t('Backup saved')}
          onClose={() => setMessage(null)}
          action={
            imported &&
            active && (
              <Button
                size="sm"
                disabled={busy || applying !== null}
                onClick={() => void apply(active.id)}
              >
                {t('Apply {name}', { name: active.name })}
              </Button>
            )
          }
        >
          {message}
        </Message>
      )}
      <Problems problems={problems} />

      {chosen && (
        <Dialog
          title={t('Replace everything with this backup?')}
          onClose={() => !busy && setChosen(null)}
          footer={
            <>
              <Button
                data-first
                variant="outline"
                disabled={busy}
                onClick={() => setChosen(null)}
              >
                {t('Cancel')}
              </Button>
              <Button disabled={busy} onClick={() => void restore(chosen)}>
                {busy ? t('Importing…') : t('Replace and import')}
              </Button>
            </>
          }
        >
          <dl className="card rows bg-secondary">
            {[
              [t('File'), chosen.path.split(/[\\/]/).at(-1)],
              [t('Themes'), chosen.profiles.join(', ') || t('None')],
              [t('Pictures and wallpapers'), chosen.pictures],
              [t('Palette colors'), chosen.colors],
            ].map(([name, value]) => (
              <div key={name} className="flex gap-4 px-3.5 py-2">
                <dt className="muted shrink-0">{name}</dt>
                <dd className="tn min-w-0 flex-1 text-right break-words">
                  {value}
                </dd>
              </div>
            ))}
          </dl>
          <p className="muted">
            {t(
              'Your present themes, palette and settings are replaced. A copy of them is kept, and your saved wallpapers stay.',
            )}
          </p>
        </Dialog>
      )}
    </>
  );
}
