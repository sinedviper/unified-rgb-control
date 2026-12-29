import { cn } from 'cn';
import { Fan, Pencil, Plus, ShieldCheck, Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { t } from '@/i18n';
import { EmptyState } from '@/components/EmptyState';
import { LoadError } from '@/components/LoadError';
import { Page } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { Choice } from '@/components/ui/choice';
import { CommitLine } from '@/components/ui/commit-line';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Field } from '@/components/ui/field';
import { Problems } from '@/components/ui/message';
import { choiceKey, profileName } from '@/features/fans/curves';
import { FanEditor } from '@/features/fans/FanEditor';
import { HelperCard } from '@/features/fans/HelperCard';
import { Spark } from '@/features/fans/Spark';
import { NameDialog } from '@/features/profiles/ThemeDialogs';
import { useReadings } from '@/features/system/useReadings';
import {
  deleteFanProfile,
  getFans,
  saveFanProfile,
  selectFans,
  setFanHelper,
  type FanCurve,
  type FansView,
} from '@/services/backend';

/** Changes that are not saved yet. */
interface Draft {
  /** The own profile that is changed, or null for a new one. */
  id: number | null;
  name: string;
  curves: FanCurve[];
}

export function FansPage() {
  const readings = useReadings();
  const [view, setView] = useState<FansView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [openKey, setOpenKey] = useState<string | null>(null);
  const [fanIndex, setFanIndex] = useState(0);
  const [draft, setDraft] = useState<Draft | null>(null);
  /** Starts the editor afresh. */
  const [revision, setRevision] = useState(0);
  const [dialog, setDialog] = useState<'rename' | 'delete' | 'service' | null>(
    null,
  );

  /** Counts up to read again. */
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let ignore = false;
    getFans().then(
      (loaded) => !ignore && setView(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, [attempt]);

  /** Resolves to whether it worked. */
  async function run(action: () => Promise<unknown>) {
    setBusy(true);
    setError(null);
    let worked = true;
    try {
      await action();
    } catch (reason) {
      worked = false;
      setError(String(reason));
    }
    try {
      setView(await getFans());
    } catch (reason) {
      setError(String(reason));
    }
    setBusy(false);
    return worked;
  }

  const problems = [error, view?.problem].filter((text) => text != null);
  if (!view || view.helper === 'unsupported') {
    return (
      <Page title={t('Fans')}>
        {!view && error && (
          <LoadError
            title={t('Could not read the fans')}
            error={error}
            onRetry={() => {
              setError(null);
              setAttempt(attempt + 1);
            }}
          />
        )}
        {view && (
          <EmptyState icon={Fan} title={t('Not available on this PC')}>
            {t(
              'Fans can only be controlled on the motherboards MSI PRO B850M-A WIFI PZ and Gigabyte B550M AORUS ELITE AX.',
            )}
          </EmptyState>
        )}
      </Page>
    );
  }

  const { fans, helper, program } = view;
  const profiles = view.profiles.map((profile) => ({
    ...profile,
    name: profileName(profile),
  }));
  const isReady = helper === 'ready';
  const selectedKey = choiceKey(view.selected);
  const open =
    profiles.find(({ choice }) => choiceKey(choice) === openKey) ??
    profiles.find(({ choice }) => choiceKey(choice) === selectedKey) ??
    profiles[0];
  const key = choiceKey(open.choice);
  const ownId = open.choice.type === 'own' ? open.choice.id : null;
  const curves = draft?.curves ?? open.curves;
  const usualCurves =
    profiles.find(({ choice }) => choice.type === 'balanced')?.curves ?? [];

  function newName() {
    const names = profiles.map(({ name }) => name);
    let name = t('My fans');
    for (let i = 2; names.includes(name); i++) name = t('My fans {i}', { i });
    return name;
  }

  function changeCurve(curve: FanCurve) {
    setDraft({
      // Only own profiles can be changed. Others give a new one.
      id: draft ? draft.id : ownId,
      name: draft?.name ?? (ownId === null ? newName() : open.name),
      curves: (curves ?? usualCurves).map((old, i) =>
        i === fanIndex ? curve : old,
      ),
    });
  }

  function discard() {
    setDraft(null);
    setRevision((old) => old + 1);
  }

  async function save({ id, name, curves }: Draft, use: boolean) {
    await run(async () => {
      const saved = await saveFanProfile(id, name, curves);
      discard();
      setOpenKey(`own-${saved}`);
      if (use) await selectFans({ type: 'own', id: saved });
    });
  }

  function describe({ id }: Draft) {
    if (id !== null)
      return t('Your changes to {name} are not saved', { name: open.name });
    return ownId === null
      ? t('{name} is built in, so your changes become a new profile', {
          name: open.name,
        })
      : t('This copy of {name} becomes a new profile', { name: open.name });
  }

  const fan = fans[fanIndex];
  return (
    <>
      <header className="head fhead">
        <h1 className="title">{t('Fans')}</h1>
        <Choice
          legend={t('Fan profile')}
          hideLegend
          options={profiles.map(({ choice, name }) => ({
            value: choiceKey(choice),
            label: name,
            tag: choiceKey(choice) === selectedKey ? t('In use') : undefined,
          }))}
          value={key}
          disabled={draft !== null}
          onChange={setOpenKey}
        />
        {!draft && (
          <>
            <Button
              variant="ghost"
              disabled={busy}
              onClick={() =>
                setDraft({
                  id: null,
                  name: newName(),
                  curves: open.curves ?? usualCurves,
                })
              }
            >
              <Plus />
              {t('New profile')}
            </Button>
            <span className="flex-1" />
            {ownId !== null && (
              <>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={t('Rename {name}', { name: open.name })}
                  title={t('Rename')}
                  disabled={busy}
                  onClick={() => setDialog('rename')}
                >
                  <Pencil />
                </Button>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={t('Delete {name}', { name: open.name })}
                  title={
                    key === selectedKey
                      ? t('A profile in use cannot be deleted')
                      : t('Delete')
                  }
                  disabled={busy || key === selectedKey}
                  onClick={() => setDialog('delete')}
                >
                  <Trash2 />
                </Button>
              </>
            )}
            {key !== selectedKey && (
              <Button
                disabled={busy || !isReady}
                onClick={() => void run(() => selectFans(open.choice))}
              >
                <span className="max-w-60 truncate">
                  {t('Use {name}', { name: open.name })}
                </span>
              </Button>
            )}
          </>
        )}
      </header>

      {(problems.length > 0 || !isReady) && (
        <div className="flex flex-col gap-3 px-6 pb-4">
          <Problems problems={problems} />
          <HelperCard
            state={helper}
            program={program}
            busy={busy}
            onInstall={() => void run(() => setFanHelper(true))}
          />
        </div>
      )}

      <div className="fans">
        <div className="flex min-h-0 flex-col gap-3.5 overflow-auto">
          <p className="flex items-baseline gap-2.5 px-3.5">
            <span className="tn text-[40px]/11 font-medium tracking-tight">
              {readings?.cpuTemperature ?? '–'} °C
            </span>
            <span className="muted">{t('processor now')}</span>
          </p>
          <fieldset className="card p-1">
            <legend className="sr-only">{t('Fan')}</legend>
            {fans.map(({ name, sensor }, index) => {
              const turns = readings?.[sensor] ?? null;
              return (
                <label key={name} className="fan-row">
                  <input
                    type="radio"
                    name="fan"
                    className="sr-only"
                    checked={index === fanIndex}
                    onChange={() => setFanIndex(index)}
                  />
                  <span className={cn('truncate', index === fanIndex && 'lab')}>
                    {name}
                  </span>
                  <span className="spark">
                    {curves && (
                      <Spark curve={curves[index]} className="h-7.5" />
                    )}
                  </span>
                  <span className="small muted tn">
                    {turns === 0
                      ? t('{speed} rpm, nothing connected?', { speed: turns })
                      : t('{speed} rpm', { speed: turns ?? '–' })}
                  </span>
                </label>
              );
            })}
          </fieldset>
          <span className="flex-1" />
          {isReady && (
            <div className="small flex items-center gap-2.5 px-3.5">
              <ShieldCheck className="ic" aria-hidden />
              <span className="flex-1">{t('Fan service is ready')}</span>
              <Button
                size="sm"
                variant="ghost"
                title={t('The fans go back to the curves of {program}', {
                  program,
                })}
                disabled={busy}
                onClick={() => setDialog('service')}
              >
                {t('Remove')}
              </Button>
            </div>
          )}
        </div>
        {curves ? (
          <FanEditor
            key={`${key} ${fanIndex} ${revision}`}
            fan={fan}
            curve={curves[fanIndex]}
            usualCurve={usualCurves[fanIndex]}
            limits={view}
            temperature={readings?.cpuTemperature ?? null}
            onChange={changeCurve}
          />
        ) : (
          <EmptyState icon={Fan} title={t('Set in {program}', { program })}>
            {t(
              'The fans follow the curves you have chosen there. Take another profile, or make your own, to control them here.',
            )}
          </EmptyState>
        )}
      </div>

      {draft && (
        <CommitLine bar mode="wait" note={describe(draft)}>
          <Field
            label={t('Profile name')}
            className="w-42"
            maxLength={40}
            value={draft.name}
            onChange={(event) =>
              setDraft({ ...draft, name: event.target.value })
            }
          />
          <Button variant="ghost" disabled={busy} onClick={discard}>
            {t('Discard')}
          </Button>
          <Button
            variant="outline"
            disabled={busy || draft.name.trim() === ''}
            onClick={() => void save(draft, false)}
          >
            {t('Save')}
          </Button>
          <Button
            disabled={busy || draft.name.trim() === '' || !isReady}
            onClick={() => void save(draft, true)}
          >
            {t('Save and use')}
          </Button>
        </CommitLine>
      )}

      {dialog === 'rename' && (
        <NameDialog
          title={t('Rename {name}', { name: open.name })}
          confirm={t('Rename')}
          name={open.name}
          onClose={() => setDialog(null)}
          onConfirm={async (name) => {
            await run(() =>
              saveFanProfile(ownId, name, open.curves ?? usualCurves),
            );
          }}
        />
      )}
      {dialog === 'delete' && ownId !== null && (
        <ConfirmDialog
          title={t('Delete {name}?', { name: open.name })}
          action={t('Delete {name}', { name: open.name })}
          busy={busy}
          onConfirm={() => run(() => deleteFanProfile(ownId))}
          onClose={() => setDialog(null)}
        >
          {t(
            'Themes that bring it along no longer change the fans. This cannot be undone.',
          )}
        </ConfirmDialog>
      )}
      {dialog === 'service' && (
        <ConfirmDialog
          title={t('Remove the fan service?')}
          action={t('Remove service')}
          busy={busy}
          onConfirm={() => run(() => setFanHelper(false))}
          onClose={() => setDialog(null)}
        >
          {t(
            'The fans go back to the curves of {program}. Your profiles stay, and you can allow the service again later. Windows asks you to confirm.',
            { program },
          )}
        </ConfirmDialog>
      )}
    </>
  );
}
