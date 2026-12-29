import { Gauge, Type, RefreshCw } from 'lucide-react';
import { useEffect, useRef, useState, type CSSProperties } from 'react';
import { t, tName } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Problems } from '@/components/ui/message';
import { LoadError } from '@/components/LoadError';
import { Progress } from '@/components/ui/progress';
import { CropDialog } from '@/features/profiles/CropDialog';
import {
  chooseProfilePicture,
  getCropSource,
  getProfileLayers,
  chooseEngineVideo,
  readChosenVideo,
  reconnectDisplay,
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
import { BackgroundSettings } from './BackgroundSettings';
import { DisplayCanvas } from './DisplayCanvas';
import { DisplaySearch } from './DisplaySearch';
import { LayerList } from './LayerList';
import { MAX_LAYERS, newLayer, SENSORS } from './layers';
import { LayerSettings } from './LayerSettings';
import { convertVideo } from './video';

const SAVE_DELAY_MS = 250;

/** Needs a `key` per profile, because it keeps the layers being edited. */
export function DisplayEditor({
  profile,
  display,
  active,
}: {
  profile: Profile;
  display: DisplaySize;
  active: boolean;
}) {
  const { id, hasPicture } = profile;
  const { run, busy, load } = useProfileStore();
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

  /** Counts up to read again. */
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let ignore = false;
    getProfileLayers(id).then(
      (loaded) => !ignore && setLayers(loaded),
      (reason: unknown) => !ignore && setError(String(reason)),
    );
    return () => {
      ignore = true;
    };
  }, [id, attempt]);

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
  }, [id, hasPicture, pictureVersion, attempt]);

  if (!layers) {
    return (
      error && (
        <LoadError
          title={t('Could not read the display of this theme')}
          error={error}
          className="mx-6 mt-4"
          onRetry={() => {
            setError(null);
            setAttempt(attempt + 1);
          }}
        />
      )
    );
  }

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

  function remove(layerId: number) {
    change(layers!.filter((l) => l.id !== layerId));
    if (layerId === selected) setSelected(null);
  }

  /** `choose` lets the user or the search decide what to show. */
  async function choosePicture(
    choose: () => ReturnType<typeof chooseProfilePicture>,
  ) {
    let chosen = false;
    const worked = await run(id, async () => {
      const choice = await choose();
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
          return [t('The video is long, so only the first minute is used.')];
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
    <div className="editor">
      {cropping && (
        <CropDialog
          id={id}
          onClose={() => {
            setCropping(false);
            showNewPicture();
          }}
        />
      )}
      {searching && (
        <DisplaySearch
          id={id}
          display={display}
          onChanged={showNewPicture}
          onVideo={(video) => {
            setSearching(false);
            void choosePicture(async () => {
              await chooseEngineVideo(video);
              return 'video';
            });
          }}
          onClose={() => setSearching(false)}
        />
      )}

      <aside aria-label={t('Layers')} className="side l">
        <div className="flex gap-2">
          <Button
            variant="outline"
            size="sm"
            className="flex-1"
            title={t('Add a text')}
            disabled={full}
            onClick={() => add({ type: 'text', text: t('Text') })}
          >
            <Type /> {t('Text')}
          </Button>
          <Button
            variant="outline"
            size="sm"
            className="flex-1"
            title={t('Add a reading, for example a temperature')}
            disabled={full}
            onClick={() =>
              add({
                type: 'sensor',
                sensor: 'cpuLoad',
                label: tName(SENSORS.cpuLoad.label),
              })
            }
          >
            <Gauge /> {t('Reading')}
          </Button>
        </div>
        <LayerList
          layers={layers}
          selected={layer?.id ?? null}
          onSelect={setSelected}
          onSwap={swap}
          onDelete={remove}
        />
      </aside>

      <div className="stage">
        <div
          className="screen"
          style={
            {
              '--w': `${display.width}px`,
              '--r': display.width / display.height,
            } as CSSProperties
          }
        >
          <DisplayCanvas
            className=""
            display={display}
            picture={hasPicture ? picture : null}
            layers={layers}
            readings={readings}
            selected={selected}
            onSelect={setSelected}
            onMove={(layerId, x, y) => edit(layerId, { x, y })}
            onDelete={remove}
          />
        </div>
        {progress !== null ? (
          <div className="flex w-full max-w-160 items-center gap-3">
            <span role="status" className="small tn shrink-0">
              {progress < 100
                ? t('Converting video, {progress}%', { progress })
                : t('Checking video…')}
            </span>
            <div className="flex-1">
              <Progress label={t('Converting video')} value={progress} />
            </div>
            <Button
              variant="outline"
              size="sm"
              disabled={progress === 100}
              onClick={() => conversion.current?.abort()}
            >
              {t('Cancel')}
            </Button>
          </div>
        ) : (
          <p className="small muted text-center">
            {t('{size}, the full display.', {
              size: `${display.width} × ${display.height}`,
            })}{' '}
            {active
              ? t('The cooler shows this now.')
              : t('The cooler shows it when you apply this theme.')}
            {active && (
              <Button
                variant="ghost"
                size="sm"
                className="ml-2"
                title={t(
                  'If the display shows its own picture instead of this one',
                )}
                onClick={() => {
                  reconnectDisplay().catch((reason: unknown) =>
                    setError(String(reason)),
                  );
                }}
              >
                <RefreshCw />
                {t('Send again')}
              </Button>
            )}
          </p>
        )}
      </div>

      <aside aria-label={t('Settings')} className="side r">
        {error && <Problems problems={[error]} />}
        {layer ? (
          <LayerSettings
            key={layer.id}
            layer={layer}
            display={display}
            onChange={(changes) => edit(layer.id, changes)}
            onDelete={() => remove(layer.id)}
          />
        ) : (
          <BackgroundSettings
            hasPicture={hasPicture}
            disabled={busy !== null}
            onChoose={() => void choosePicture(() => chooseProfilePicture(id))}
            onSearch={() => setSearching(true)}
            onCrop={() => setCropping(true)}
            onRemove={() => void run(id, () => removeProfilePicture(id))}
          />
        )}
      </aside>
    </div>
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
