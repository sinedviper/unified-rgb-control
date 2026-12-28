import { useEffect, useRef, useState } from 'react';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { Problems } from '@/components/ui/message';
import { Slider } from '@/components/ui/slider';
import {
  getCropSource,
  setProfileCrop,
  type Crop,
  type CropSource,
} from '@/services/backend';
import { useProfileStore } from '@/stores/profileStore';
import { areaAt, maxZoom, resizeFromCorner, zoomOf, zoomTo } from './crop';

const CORNERS = [
  { left: true, top: true, className: 'top-0 left-0 cursor-nwse-resize' },
  { left: false, top: true, className: 'top-0 right-0 cursor-nesw-resize' },
  { left: true, top: false, className: 'bottom-0 left-0 cursor-nesw-resize' },
  { left: false, top: false, className: 'right-0 bottom-0 cursor-nwse-resize' },
];

const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-0.01, 0],
  ArrowRight: [0.01, 0],
  ArrowUp: [0, -0.01],
  ArrowDown: [0, 0.01],
};

export function CropDialog({
  id,
  onClose,
}: {
  id: number;
  onClose: () => void;
}) {
  const { run, busy } = useProfileStore();
  const [source, setSource] = useState<CropSource | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [crop, setCrop] = useState<Crop | null>(null);

  useEffect(() => {
    let ignore = false;
    getCropSource(id).then(
      (loaded) => {
        if (ignore) return;
        const ratio = ratioOf(loaded);
        const { crop: saved } = loaded;
        setSource(loaded);
        setCrop(
          saved
            ? areaAt(saved.x, saved.y, saved.width, ratio)
            : zoomTo({ x: 0, y: 0, width: 1, height: 1 }, 1, ratio),
        );
      },
      (reason: unknown) => {
        if (!ignore) setError(String(reason));
      },
    );
    return () => {
      ignore = true;
    };
  }, [id]);

  async function save() {
    if (!crop) return;
    await run(id, () => setProfileCrop(id, crop));
    onClose();
  }

  return (
    <Dialog
      title={t('Choose the visible area')}
      width={600}
      onClose={onClose}
      footer={
        <>
          <Button data-first variant="outline" onClick={onClose}>
            {t('Cancel')}
          </Button>
          <Button disabled={!crop || busy !== null} onClick={() => void save()}>
            {t('Use this area')}
          </Button>
        </>
      }
    >
      <p className="muted">
        {source ? describe(source) : t('Reading the picture…')}
      </p>
      {error && <Problems problems={[error]} />}
      {source && crop && (
        <>
          <CropArea source={source} crop={crop} onChange={setCrop} />
          <Slider
            label={t('Zoom')}
            min={100}
            max={Math.round(maxZoom * 100)}
            value={Math.round(zoomOf(crop, ratioOf(source)) * 100)}
            onChange={(zoom) =>
              setCrop(zoomTo(crop, zoom / 100, ratioOf(source)))
            }
          />
        </>
      )}
    </Dialog>
  );
}

function CropArea({
  source,
  crop,
  onChange,
}: {
  source: CropSource;
  crop: Crop;
  onChange: (crop: Crop) => void;
}) {
  const area = useRef<HTMLDivElement>(null);
  /** Applies a pointer position to the crop as it was when dragging began. */
  const drag = useRef<((x: number, y: number) => Crop) | null>(null);
  const ratio = ratioOf(source);
  const aspect = source.width / source.height;

  function toPicture(event: React.PointerEvent) {
    const box = area.current!.getBoundingClientRect();
    return {
      x: (event.clientX - box.left) / box.width,
      y: (event.clientY - box.top) / box.height,
    };
  }

  function startMove(event: React.PointerEvent) {
    const start = toPicture(event);
    drag.current = (x, y) =>
      areaAt(crop.x + x - start.x, crop.y + y - start.y, crop.width, ratio);
    event.currentTarget.setPointerCapture(event.pointerId);
  }

  function startResize(
    event: React.PointerEvent,
    corner: { left: boolean; top: boolean },
  ) {
    event.stopPropagation();
    drag.current = (x, y) => resizeFromCorner(crop, corner, { x, y }, ratio);
    event.currentTarget.setPointerCapture(event.pointerId);
  }

  return (
    <div
      ref={area}
      className="relative mx-auto touch-none overflow-hidden bg-black select-none"
      style={{
        aspectRatio: aspect,
        width: `min(100%, ${55 * aspect}vh)`,
      }}
      onPointerMove={(event) => {
        if (!drag.current) return;
        const { x, y } = toPicture(event);
        onChange(drag.current(x, y));
      }}
      onPointerUp={() => (drag.current = null)}
      onPointerCancel={() => (drag.current = null)}
    >
      <img
        src={source.picture}
        alt=""
        draggable={false}
        className="size-full"
      />
      <div
        role="group"
        tabIndex={0}
        aria-label={t('Visible area. Move it with the arrow keys.')}
        className="absolute cursor-move shadow-[0_0_0_9999px_rgb(0_0_0/0.65)] outline-2 -outline-offset-2 outline-white focus-visible:outline-4"
        style={{
          left: `${crop.x * 100}%`,
          top: `${crop.y * 100}%`,
          width: `${crop.width * 100}%`,
          height: `${crop.height * 100}%`,
        }}
        onPointerDown={startMove}
        onKeyDown={(event) => {
          const step = ARROWS[event.key];
          if (!step) return;
          event.preventDefault();
          onChange(
            areaAt(crop.x + step[0], crop.y + step[1], crop.width, ratio),
          );
        }}
      >
        {CORNERS.map((corner) => (
          <span
            key={corner.className}
            className={`absolute size-4 bg-white ${corner.className}`}
            onPointerDown={(event) => startResize(event, corner)}
          />
        ))}
      </div>
    </div>
  );
}

function ratioOf({ width, height, display }: CropSource) {
  return display.width / display.height / (width / height);
}

function describe({ display }: CropSource) {
  const size = `${display.width} × ${display.height}`;
  return display.confirmed
    ? t('The frame has the shape of your display ({size}).', { size })
    : t(
        'The display could not be asked for its size, so the frame uses {size}.',
        { size },
      );
}
