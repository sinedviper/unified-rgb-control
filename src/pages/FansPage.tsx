import { cn } from 'cn';
import { Fan, Pencil, Plus, ShieldCheck, Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { EmptyState } from '@/components/EmptyState';
import { LoadError } from '@/components/LoadError';
import { Page } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { Choice } from '@/components/ui/choice';
import { CommitLine } from '@/components/ui/commit-line';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Field } from '@/components/ui/field';
import { Problems } from '@/components/ui/message';
import { choiceKey, FAN_SENSORS } from '@/features/fans/curves';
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
      <Page title="Fans">
        {!view && error && (
          <LoadError
            what="the fans"
            error={error}
            onRetry={() => {
              setError(null);
              setAttempt(attempt + 1);
            }}
          />
        )}
        {view && (
          <EmptyState icon={Fan} title="Not available on this PC">
            Fans can only be controlled on the motherboard MSI PRO B850M-A WIFI
            PZ.
          </EmptyState>
        )}
      </Page>
    );
  }

  const { fans, profiles, helper } = view;
  const isReady = helper === 'ready';
  const selectedKey = choiceKey(view.selected);
  const open =
    profiles.find(({ choice }) => choiceKey(choice) === openKey) ??
    profiles.find(({ choice }) => choiceKey(choice) === selectedKey) ??
    profiles[0];
  const key = choiceKey(open.choice);
  const ownId = open.choice.type === 'own' ? open.choice.id : null;
  const curves = draft?.curves ?? open.curves;
  const usual =
    profiles.find(({ choice }) => choice.type === 'balanced') ?? open;

  function newName() {
    const names = profiles.map(({ name }) => name);
    let name = 'My fans';
    for (let i = 2; names.includes(name); i++) name = `My fans ${i}`;
    return name;
  }

  function changeCurve(curve: FanCurve) {
    setDraft({
      // Only own profiles can be changed. Others give a new one.
      id: draft ? draft.id : ownId,
      name: draft?.name ?? (ownId === null ? newName() : open.name),
      curves: curves.map((old, i) => (i === fanIndex ? curve : old)),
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
    if (id !== null) return `Your changes to ${open.name} are not saved`;
    return ownId === null
      ? `${open.name} is built in, so your changes become a new profile`
      : `This copy of ${open.name} becomes a new profile`;
  }

  const fan = fans[fanIndex];
  return (
    <>
      <header className="head px-6 pt-5">
        <h1 className="title">Fans</h1>
        <Choice
          legend="Fan profile"
          hideLegend
          options={profiles.map(({ choice, name }) => ({
            value: choiceKey(choice),
            label: name,
            tag: choiceKey(choice) === selectedKey ? 'In use' : undefined,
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
                setDraft({ id: null, name: newName(), curves: open.curves })
              }
            >
              <Plus />
              New profile
            </Button>
            <span className="flex-1" />
            {ownId !== null && (
              <>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={`Rename ${open.name}`}
                  title="Rename"
                  disabled={busy}
                  onClick={() => setDialog('rename')}
                >
                  <Pencil />
                </Button>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={`Delete ${open.name}`}
                  title={
                    key === selectedKey
                      ? 'A profile in use cannot be deleted'
                      : 'Delete'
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
                <span className="max-w-40 truncate">Use {open.name}</span>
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
            <span className="muted">processor now</span>
          </p>
          <fieldset className="card p-1">
            <legend className="sr-only">Fan</legend>
            {fans.map(({ name }, index) => {
              const turns = readings?.[FAN_SENSORS[index]] ?? null;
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
                    <Spark curve={curves[index]} className="h-7.5" />
                  </span>
                  <span className="small muted tn">
                    {turns ?? '–'} rpm
                    {turns === 0 && ', nothing connected?'}
                  </span>
                </label>
              );
            })}
          </fieldset>
          <span className="flex-1" />
          {isReady && (
            <div className="small flex items-center gap-2.5 px-3.5">
              <ShieldCheck className="ic" aria-hidden />
              <span className="flex-1">Fan service is ready</span>
              <Button
                size="sm"
                variant="ghost"
                title="The fans go back to the curves of MSI Center"
                disabled={busy}
                onClick={() => setDialog('service')}
              >
                Remove
              </Button>
            </div>
          )}
        </div>
        <FanEditor
          key={`${key} ${fanIndex} ${revision}`}
          fan={fan}
          curve={curves[fanIndex]}
          usualCurve={usual.curves[fanIndex]}
          limits={view}
          temperature={readings?.cpuTemperature ?? null}
          onChange={changeCurve}
        />
      </div>

      {draft && (
        <CommitLine bar mode="wait" note={describe(draft)}>
          <Field
            label="Profile name"
            className="w-42"
            maxLength={40}
            value={draft.name}
            onChange={(event) =>
              setDraft({ ...draft, name: event.target.value })
            }
          />
          <Button variant="ghost" disabled={busy} onClick={discard}>
            Discard
          </Button>
          <Button
            variant="outline"
            disabled={busy || draft.name.trim() === ''}
            onClick={() => void save(draft, false)}
          >
            Save
          </Button>
          <Button
            disabled={busy || draft.name.trim() === '' || !isReady}
            onClick={() => void save(draft, true)}
          >
            Save and use
          </Button>
        </CommitLine>
      )}

      {dialog === 'rename' && (
        <NameDialog
          title={`Rename ${open.name}`}
          confirm="Rename"
          name={open.name}
          onClose={() => setDialog(null)}
          onConfirm={async (name) => {
            await run(() => saveFanProfile(ownId, name, open.curves));
          }}
        />
      )}
      {dialog === 'delete' && ownId !== null && (
        <ConfirmDialog
          title={`Delete ${open.name}?`}
          action={`Delete ${open.name}`}
          busy={busy}
          onConfirm={() => run(() => deleteFanProfile(ownId))}
          onClose={() => setDialog(null)}
        >
          Themes that bring it along no longer change the fans. This cannot be
          undone.
        </ConfirmDialog>
      )}
      {dialog === 'service' && (
        <ConfirmDialog
          title="Remove the fan service?"
          action="Remove service"
          busy={busy}
          onConfirm={() => run(() => setFanHelper(false))}
          onClose={() => setDialog(null)}
        >
          The fans go back to the curves of MSI Center. Your profiles stay, and
          you can allow the service again later. Windows asks you to confirm.
        </ConfirmDialog>
      )}
    </>
  );
}
