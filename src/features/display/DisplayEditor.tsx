import {
  ChevronDown,
  ChevronUp,
  Gauge,
  Image,
  Search,
  Trash2,
  Type,
} from 'lucide-react';
import { cn } from 'cn';
import { useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { CropDialog } from '@/features/profiles/CropDialog';
import {
  chooseProfilePicture,
  getCropSource,
  getProfileLayers,
  readChosenVideo,
  removeProfilePicture,
  setProfileLayers,
  setProfileVideo,
  type CropSource,
  type DisplaySize,
  type Layer,
  type LayerContent,
  type Profile,
} from '@/services/backend';
import { useReadings } from '@/features/system/useReadings';
import { useProfileStore } from '@/stores/profileStore';
import { DisplayCanvas } from './DisplayCanvas';
import { DisplaySearch } from './DisplaySearch';
import { layerName, MAX_LAYERS, newLayer, SENSORS } from './layers';
import { LayerSettings } from './LayerSettings';
import { convertVideo } from './video';

const SAVE_DELAY_MS = 250;

/** Needs a `key` per profile, because it keeps the layers being edited. */
export function DisplayEditor({
  profile,
  active,
  display,
}: {
  profile: Profile;
  active: boolean;
  display: DisplaySize;
}) {
  const { id, name, hasPicture } = profile;
  const { apply, run, busy, load } = useProfileStore();
  const [layers, setLayers] = useState<Layer[] | null>(null);
  const [selected, setSelected] = useState<number | null>(null);
  const [picture, setPicture] = useState<CropSource | null>(null);
  /** Increases whenever the picture or its visible area changed. */
  const [pictureVersion, setPictureVersion] = useState(0);
  const [cropping, setCropping] = useState(false);
  const [searching, setSearching] = useState(false);
  const [error, setError] = useState<string | null>(null);
  /** Percent of the video that is converted. */
  const [progress, setProgress] = useState<number | null>(null);
  const conversion = useRef<AbortController | null>(null);
  useEffect(() => () => conversion.current?.abort(), []);
  const readings = useReadings();
  const save = useSavedLayers(id, setError, load);

  useEffect(() => {
    let ignore = false;
    getProfileLayers(id).then(
      (loaded) => !ignore && setLayers(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, [id]);

  useEffect(() => {
    if (!hasPicture) return;
    let ignore = false;
    getCropSource(id).then(
      (loaded) => !ignore && setPicture(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, [id, hasPicture, pictureVersion]);

  if (!layers) return error && <p role="alert">{error}</p>;

  const layer = layers.find((l) => l.id === selected);

  function change(next: Layer[]) {
    setLayers(next);
    save(next);
  }

  function edit(layerId: number, changes: Partial<Layer>) {
    change(layers!.map((l) => (l.id === layerId ? { ...l, ...changes } : l)));
  }

  function add(content: LayerContent) {
    const added = newLayer(layers!, content);
    change([...layers!, added]);
    setSelected(added.id);
  }

  function swap(index: number, other: number) {
    const next = [...layers!];
    [next[index], next[other]] = [next[other], next[index]];
    change(next);
  }

  async function choosePicture() {
    let chosen = false;
    const worked = await run(id, async () => {
      const choice = await chooseProfilePicture(id);
      chosen = choice === 'picture';
      if (choice !== 'video') return;
      const controller = new AbortController();
      conversion.current = controller;
      setProgress(0);
      try {
        const { picture: converted, isCut } = await convertVideo(
          await readChosenVideo(),
          display,
          controller.signal,
          setProgress,
        );
        await setProfileVideo(id, converted);
        chosen = true;
        if (isCut)
          return ['The video is long, so only the first minute is used.'];
      } catch (reason) {
        if (!controller.signal.aborted) throw reason;
      } finally {
        setProgress(null);
      }
    });
    if (!worked || !chosen) return;
    setPictureVersion((version) => version + 1);
    setCropping(true);
  }

  const showNewPicture = () => setPictureVersion((version) => version + 1);

  const full = layers.length >= MAX_LAYERS;

  return (
    <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_18rem]">
      {cropping && (
        <CropDialog
          id={id}
          name={name}
          onClose={() => {
            setCropping(false);
            setPictureVersion((version) => version + 1);
          }}
        />
      )}

      <div>
        <DisplayCanvas
          display={display}
          picture={hasPicture ? picture : null}
          layers={layers}
          readings={readings}
          selected={selected}
          onSelect={setSelected}
          onMove={(layerId, x, y) => edit(layerId, { x, y })}
        />
        <div className="mt-4 flex items-center justify-between gap-4 text-sm text-muted-foreground">
          {active ? (
            <p>Changes appear on the display right away and are saved.</p>
          ) : (
            <>
              <p>Changes are saved. Apply the profile to see them.</p>
              <Button
                size="sm"
                disabled={busy !== null}
                onClick={() => void apply(id)}
              >
                {busy === id ? 'Working…' : 'Apply'}
              </Button>
            </>
          )}
        </div>
        {error && (
          <p role="alert" className="mt-3 text-sm text-destructive">
            {error}
          </p>
        )}
      </div>

      <div className="space-y-6 rounded-xl border bg-card p-4">
        <section>
          <h2 className="text-sm font-medium">Layers</h2>
          <div className="mt-3 flex gap-2">
            <Button
              variant="outline"
              size="sm"
              className="flex-1"
              disabled={full}
              onClick={() => add({ type: 'text', text: 'Text' })}
            >
              <Type /> Add text
            </Button>
            <Button
              variant="outline"
              size="sm"
              className="flex-1"
              disabled={full}
              onClick={() =>
                add({
                  type: 'sensor',
                  sensor: 'cpuLoad',
                  label: SENSORS.cpuLoad.label,
                })
              }
            >
              <Gauge /> Add reading
            </Button>
          </div>

          <ul className="mt-3 space-y-1">
            {/* The front layer comes first. */}
            {layers
              .map((_, index) => index)
              .reverse()
              .map((index) => (
                <LayerRow
                  key={layers[index].id}
                  layer={layers[index]}
                  selected={layers[index].id === selected}
                  onSelect={() => setSelected(layers[index].id)}
                  onForward={
                    index < layers.length - 1
                      ? () => swap(index, index + 1)
                      : undefined
                  }
                  onBackward={
                    index > 0 ? () => swap(index, index - 1) : undefined
                  }
                  onDelete={() =>
                    change(layers.filter((l) => l.id !== layers[index].id))
                  }
                />
              ))}
            <li
              className={cn(
                'flex h-9 items-center gap-2.5 rounded-md px-2.5 text-sm',
                !layer && 'bg-accent',
              )}
            >
              <button
                type="button"
                className="flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 outline-none focus-visible:underline"
                aria-pressed={!layer}
                onClick={() => setSelected(null)}
              >
                <Image className="size-4 text-muted-foreground" aria-hidden />
                {hasPicture ? 'Picture' : 'Black background'}
              </button>
            </li>
          </ul>
        </section>

        <section className="border-t pt-4">
          {layer ? (
            <LayerSettings
              key={layer.id}
              layer={layer}
              onChange={(changes) => edit(layer.id, changes)}
            />
          ) : (
            <div className="flex flex-col gap-2">
              <Button
                variant={hasPicture ? 'outline' : 'default'}
                size="sm"
                disabled={busy !== null}
                onClick={() => void choosePicture()}
              >
                {hasPicture ? 'Change picture' : 'Choose picture or video'}
              </Button>
              {progress !== null && (
                <div className="flex items-center justify-between gap-2 text-sm">
                  <span role="status" className="tabular-nums">
                    {progress < 100
                      ? `Converting video: ${progress}%`
                      : 'Checking video…'}
                  </span>
                  <Button
                    variant="ghost"
                    size="sm"
                    disabled={progress === 100}
                    onClick={() => conversion.current?.abort()}
                  >
                    Cancel
                  </Button>
                </div>
              )}
              <Button
                variant="outline"
                size="sm"
                aria-expanded={searching}
                onClick={() => setSearching(!searching)}
              >
                <Search />
                {searching ? 'Close search' : 'Search GIFs and pictures'}
              </Button>
              {hasPicture && (
                <>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={busy !== null}
                    onClick={() => setCropping(true)}
                  >
                    Choose visible area
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    disabled={busy !== null}
                    onClick={() => void run(id, () => removeProfilePicture(id))}
                  >
                    Remove picture
                  </Button>
                </>
              )}
              <p className="mt-1 text-sm text-muted-foreground">
                PNG, JPEG, BMP, WebP or GIF, also animated, and WebM videos of
                up to a minute, without sound.
              </p>
            </div>
          )}
        </section>
      </div>
      {searching && (
        <DisplaySearch id={id} display={display} onChanged={showNewPicture} />
      )}
    </div>
  );
}

function LayerRow({
  layer,
  selected,
  onSelect,
  onForward,
  onBackward,
  onDelete,
}: {
  layer: Layer;
  selected: boolean;
  onSelect: () => void;
  onForward?: () => void;
  onBackward?: () => void;
  onDelete: () => void;
}) {
  const name = layerName(layer);
  const Icon = layer.content.type === 'text' ? Type : Gauge;
  return (
    <li
      className={cn(
        'flex h-9 items-center rounded-md pr-1 pl-2.5 text-sm',
        selected && 'bg-accent',
      )}
    >
      <button
        type="button"
        className="flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 outline-none focus-visible:underline"
        aria-pressed={selected}
        onClick={onSelect}
      >
        <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden />
        <span className="truncate">{name}</span>
      </button>
      {[
        { label: 'Bring forward', icon: ChevronUp, action: onForward },
        { label: 'Send backward', icon: ChevronDown, action: onBackward },
        { label: 'Delete', icon: Trash2, action: onDelete },
      ].map(({ label, icon: ActionIcon, action }) => (
        <Button
          key={label}
          variant="ghost"
          size="icon-xs"
          aria-label={`${label}: ${name}`}
          title={label}
          disabled={!action}
          onClick={action}
        >
          <ActionIcon />
        </Button>
      ))}
    </li>
  );
}

/** Saves shortly after the last change, and at once when the editor closes. */
function useSavedLayers(
  id: number,
  onError: (message: string | null) => void,
  onClosed: () => Promise<void>,
) {
  const waiting = useRef<{ layers: Layer[]; timer: number } | null>(null);

  async function flush() {
    if (!waiting.current) return;
    const { layers, timer } = waiting.current;
    window.clearTimeout(timer);
    waiting.current = null;
    try {
      await setProfileLayers(id, layers);
      onError(null);
    } catch (reason) {
      onError(String(reason));
    }
  }

  const close = useRef(() => Promise.resolve());
  close.current = () => flush().then(onClosed);
  useEffect(() => () => void close.current(), []);

  return (layers: Layer[]) => {
    window.clearTimeout(waiting.current?.timer);
    const timer = window.setTimeout(() => void flush(), SAVE_DELAY_MS);
    waiting.current = { layers, timer };
  };
}
