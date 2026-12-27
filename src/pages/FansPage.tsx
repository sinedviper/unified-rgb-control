import { cn } from 'cn';
import { Check, Fan, Plus, Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { EmptyState } from '@/components/EmptyState';
import { PageHeader } from '@/components/PageHeader';
import { Button } from '@/components/ui/button';
import { choiceKey, FAN_SENSORS } from '@/features/fans/curves';
import { FanCard } from '@/features/fans/FanCard';
import { HelperCard } from '@/features/fans/HelperCard';
import { ThemeFans } from '@/features/fans/ThemeFans';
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
import { useProfileStore } from '@/stores/profileStore';

interface Draft {
  key: string;
  name: string;
  curves: FanCurve[];
}

export function FansPage() {
  const readings = useReadings();
  const [view, setView] = useState<FansView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [openKey, setOpenKey] = useState<string | null>(null);
  /** Changes that are not saved yet. */
  const [draft, setDraft] = useState<Draft | null>(null);
  /** Starts the fan cards afresh. */
  const [revision, setRevision] = useState(0);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const loadThemes = useProfileStore((state) => state.load);
  const themeProblems = useProfileStore((state) => state.problems);

  useEffect(() => {
    let ignore = false;
    getFans().then(
      (loaded) => !ignore && setView(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    void loadThemes();
    return () => {
      ignore = true;
    };
  }, [loadThemes]);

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
      await loadThemes();
    } catch (reason) {
      setError(String(reason));
    }
    setBusy(false);
    return worked;
  }

  const header = (
    <PageHeader
      title="Fans"
      description="How fast the fans of the motherboard run, depending on the temperature of the processor."
    />
  );
  const problems = [error, view?.problem, ...themeProblems].filter(Boolean);
  const alert = problems.length > 0 && (
    <div
      role="alert"
      className="mb-6 rounded-xl border border-destructive/50 px-4 py-3 text-sm"
    >
      {problems.map((problem) => (
        <p key={problem}>{problem}</p>
      ))}
    </div>
  );
  if (!view || view.helper === 'unsupported') {
    return (
      <>
        {header}
        {alert}
        {view && (
          <EmptyState icon={Fan} title="Not available on this PC">
            Fans can only be controlled on the motherboard MSI PRO B850M-A WIFI
            PZ.
          </EmptyState>
        )}
      </>
    );
  }

  const { fans, profiles, helper } = view;
  const selectedKey = choiceKey(view.selected);
  const open =
    profiles.find(({ choice }) => choiceKey(choice) === openKey) ??
    profiles.find(({ choice }) => choiceKey(choice) === selectedKey) ??
    profiles[0];
  const key = choiceKey(open.choice);
  const ownId = open.choice.type === 'own' ? open.choice.id : null;
  const current = draft?.key === key ? draft : { key, ...open };
  const isChanged = current === draft;
  const usual =
    profiles.find(({ choice }) => choice.type === 'balanced') ?? open;

  function show(next: string) {
    setOpenKey(next);
    setConfirmDelete(false);
    setError(null);
  }

  function discard() {
    setDraft(null);
    setRevision((old) => old + 1);
  }

  function edit(changes: Partial<Draft>) {
    const { curves } = current;
    const name = ownId === null && !isChanged ? newName() : current.name;
    setDraft({ key, name, curves, ...changes });
  }

  function newName() {
    const names = profiles.map(({ name }) => name);
    let name = 'My fans';
    for (let i = 2; names.includes(name); i++) name = `My fans ${i}`;
    return name;
  }

  /** A copy of what is shown. */
  async function add() {
    await run(async () => {
      const id = await saveFanProfile(null, newName(), current.curves);
      discard();
      show(`own-${id}`);
    });
  }

  /** An own profile is changed, any other one stays and gives a new one. */
  async function save(id: number | null, use: boolean) {
    const { name, curves } = current;
    await run(async () => {
      const saved = await saveFanProfile(id, name, curves);
      discard();
      show(`own-${saved}`);
      if (use) await selectFans({ type: 'own', id: saved });
    });
  }

  return (
    <>
      {header}
      {alert}
      <HelperCard
        state={helper}
        busy={busy}
        onInstall={() => void run(() => setFanHelper(true))}
      />

      <div
        role="group"
        aria-label="Fan profiles"
        className="flex flex-wrap gap-2"
      >
        {profiles.map(({ choice, name }) => {
          const itemKey = choiceKey(choice);
          return (
            <button
              key={itemKey}
              type="button"
              aria-pressed={itemKey === key}
              onClick={() => show(itemKey)}
              className={cn(
                'flex h-9 items-center gap-2 rounded-md border px-3.5 text-sm transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring',
                itemKey === key
                  ? 'border-primary bg-accent font-medium'
                  : 'text-muted-foreground hover:text-foreground',
              )}
            >
              {name}
              {itemKey === selectedKey && (
                <span className="flex items-center gap-1 font-normal text-primary">
                  <Check className="size-4" aria-hidden />
                  In use
                </span>
              )}
            </button>
          );
        })}
        <Button variant="ghost" disabled={busy} onClick={() => void add()}>
          <Plus />
          New profile
        </Button>
      </div>

      <div className="my-4 flex min-h-9 flex-wrap items-center gap-2 text-sm">
        {ownId === null && !isChanged ? (
          <p className="mr-auto text-muted-foreground">
            Change any fan below to make your own profile from this one.
          </p>
        ) : (
          <label className="mr-auto flex items-center gap-2">
            <span className="text-muted-foreground">
              {ownId === null ? 'Name of your new profile' : 'Name'}
            </span>
            <input
              maxLength={40}
              value={current.name}
              onChange={(event) => edit({ name: event.target.value })}
              className="h-9 w-48 rounded-md border bg-card px-3 outline-none focus-visible:border-ring"
            />
          </label>
        )}
        {confirmDelete && ownId !== null ? (
          <>
            <span>Delete this fan profile?</span>
            <Button variant="ghost" onClick={() => setConfirmDelete(false)}>
              Cancel
            </Button>
            <Button
              variant="destructive"
              disabled={busy}
              onClick={async () => {
                setConfirmDelete(false);
                if (await run(() => deleteFanProfile(ownId))) discard();
              }}
            >
              Delete
            </Button>
          </>
        ) : isChanged ? (
          <>
            <Button variant="ghost" onClick={discard}>
              Discard
            </Button>
            <Button
              variant="outline"
              disabled={busy || current.name.trim() === ''}
              onClick={() => void save(ownId, false)}
            >
              Save
            </Button>
            <Button
              disabled={
                busy || current.name.trim() === '' || helper !== 'ready'
              }
              onClick={() => void save(ownId, true)}
            >
              {busy ? 'Working…' : 'Save and use'}
            </Button>
          </>
        ) : (
          <>
            {ownId !== null && (
              <Button
                variant="ghost"
                size="icon"
                aria-label="Delete this fan profile"
                title={
                  key === selectedKey
                    ? 'Use another profile first'
                    : 'Delete this fan profile'
                }
                disabled={busy || key === selectedKey}
                onClick={() => setConfirmDelete(true)}
              >
                <Trash2 />
              </Button>
            )}
            <Button
              disabled={busy || helper !== 'ready'}
              onClick={() => void run(() => selectFans(open.choice))}
            >
              {busy ? 'Working…' : 'Use'}
            </Button>
          </>
        )}
      </div>

      <p className="mb-4 flex items-baseline gap-2 text-sm">
        <span className="font-display text-3xl font-semibold tabular-nums">
          {readings?.cpuTemperature ?? '–'} °C
        </span>
        <span className="text-muted-foreground">processor now</span>
      </p>

      <div className="grid items-start gap-4 md:grid-cols-2">
        {fans.map((fan, index) => (
          <FanCard
            key={`${key}-${revision}-${fan.name}`}
            fan={fan}
            curve={current.curves[index]}
            usualCurve={usual.curves[index]}
            limits={view}
            turns={readings?.[FAN_SENSORS[index]] ?? null}
            onChange={(curve) =>
              edit({
                curves: current.curves.map((old, i) =>
                  i === index ? curve : old,
                ),
              })
            }
          />
        ))}
      </div>

      <ThemeFans profiles={profiles} />

      {helper !== 'missing' && (
        <section className="mt-8 flex flex-wrap items-center justify-between gap-4 rounded-xl border bg-card px-5 py-3.5 text-sm">
          <div className="min-w-64 flex-1">
            <h2>Fan service</h2>
            <p className="mt-1 text-muted-foreground">
              Without it, the fans go back to the curves of MSI Center.
            </p>
          </div>
          <Button
            variant="outline"
            disabled={busy}
            onClick={() => void run(() => setFanHelper(false))}
          >
            Remove
          </Button>
        </section>
      )}
    </>
  );
}
