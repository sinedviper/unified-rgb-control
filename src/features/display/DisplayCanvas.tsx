import { cn } from 'cn';
import { useRef } from 'react';
import { t } from '@/i18n';
import type {
  CropSource,
  DisplaySize,
  Layer,
  Readings,
} from '@/services/backend';
import { toHex } from '@/features/lighting/color';
import { layerName, layerText } from './layers';

/** In pixels of the display. */
const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

const SHIFT = { left: '0%', center: '-50%', right: '-100%' };

const SNAP = 0.015;

function clamp(value: number) {
  return Math.min(Math.max(value, 0), 1);
}

/** Sticks to the middle of the display. */
function snap(value: number) {
  return Math.abs(value - 0.5) < SNAP ? 0.5 : clamp(value);
}

export function DisplayCanvas({
  display,
  picture,
  layers,
  readings,
  selected,
  onSelect,
  onMove,
  onDelete,
  className,
}: {
  display: DisplaySize;
  picture: CropSource | null;
  layers: Layer[];
  readings: Readings | null;
  selected: number | null;
  onSelect: (id: number | null) => void;
  onMove: (id: number, x: number, y: number) => void;
  onDelete?: (id: number) => void;
  className?: string;
}) {
  const canvas = useRef<HTMLDivElement>(null);
  /** Where the layer is relative to the pointer, in pixels. */
  const drag = useRef<{ id: number; dx: number; dy: number } | null>(null);

  function startDrag(event: React.PointerEvent, layer: Layer) {
    if (event.button !== 0) return;
    event.stopPropagation();
    onSelect(layer.id);
    const box = canvas.current!.getBoundingClientRect();
    drag.current = {
      id: layer.id,
      dx: layer.x * box.width - event.clientX,
      dy: layer.y * box.height - event.clientY,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
  }

  return (
    <div
      ref={canvas}
      className={cn(
        'relative w-full touch-none overflow-hidden bg-black select-none',
        className,
      )}
      style={{
        aspectRatio: `${display.width} / ${display.height}`,
        containerType: 'size',
        fontFamily: "'Segoe UI'",
      }}
      onPointerDown={() => onSelect(null)}
      onPointerMove={(event) => {
        if (!drag.current) return;
        const { id, dx, dy } = drag.current;
        const box = canvas.current!.getBoundingClientRect();
        onMove(
          id,
          snap((event.clientX + dx) / box.width),
          snap((event.clientY + dy) / box.height),
        );
      }}
      onPointerUp={() => (drag.current = null)}
      onPointerCancel={() => (drag.current = null)}
    >
      {picture && <Backdrop source={picture} />}
      {layers.map((layer) => (
        <button
          key={layer.id}
          type="button"
          aria-label={t('{name}. Move it with the arrow keys.', {
            name: layerName(layer),
          })}
          aria-pressed={layer.id === selected}
          className="absolute cursor-move leading-none whitespace-pre outline-offset-6 outline-white focus-visible:outline-2 aria-pressed:shadow-[0_0_0_9px_rgb(0_0_0/0.55)] aria-pressed:outline-2"
          style={{
            left: `${layer.x * 100}%`,
            top: `${layer.y * 100}%`,
            transform: `translate(${SHIFT[layer.align]}, -50%)`,
            fontSize: `${layer.size * 100}cqh`,
            fontWeight: layer.bold ? 700 : 400,
            color: toHex(layer.color),
          }}
          onPointerDown={(event) => startDrag(event, layer)}
          onFocus={() => onSelect(layer.id)}
          onKeyDown={(event) => {
            if (event.key === t('Delete')) onDelete?.(layer.id);
            const step = ARROWS[event.key];
            if (!step) return;
            event.preventDefault();
            const pixels = event.shiftKey ? 10 : 1;
            onMove(
              layer.id,
              clamp(layer.x + (step[0] * pixels) / display.width),
              clamp(layer.y + (step[1] * pixels) / display.height),
            );
          }}
        >
          {layerText(layer, readings) || ' '}
        </button>
      ))}
    </div>
  );
}

function Backdrop({ source: { picture, crop } }: { source: CropSource }) {
  if (!crop) {
    return (
      <img
        src={picture}
        alt=""
        draggable={false}
        className="absolute size-full object-cover"
      />
    );
  }
  return (
    <img
      src={picture}
      alt=""
      draggable={false}
      className="absolute max-w-none"
      style={{
        width: `${100 / crop.width}%`,
        height: `${100 / crop.height}%`,
        left: `${(-crop.x / crop.width) * 100}%`,
        top: `${(-crop.y / crop.height) * 100}%`,
      }}
    />
  );
}
