import { cn } from 'cn';
import { Pipette } from 'lucide-react';
import { Popover } from 'radix-ui';
import { useState, type CSSProperties, type PointerEvent } from 'react';
import { parseHex, toHex } from '@/features/lighting/color';
import { toHsv, toRgb, type Hsv } from '@/features/lighting/hsv';
import { t } from '@/i18n';
import type { Rgb } from '@/services/backend';
import { Field } from './field';

/** Shows a color and opens a picker for it. */
export function ColorButton({
  label = t('Color'),
  value,
  className,
  onChange,
}: {
  label?: string;
  value: Rgb;
  className?: string;
  onChange: (color: Rgb) => void;
}) {
  const hex = toHex(value);
  return (
    <Popover.Root>
      <Popover.Trigger
        className={cn('sel tn', className)}
        aria-label={`${label}: ${hex}`}
      >
        <span className="flex items-center gap-2">
          <span
            className="size-5 shrink-0 rounded-[5px] shadow-[inset_0_0_0_1px_rgb(255_255_255/0.3)]"
            style={{ background: hex }}
          />
          {hex}
        </span>
        <Pipette className="ic muted" aria-hidden />
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          sideOffset={6}
          align="start"
          collisionPadding={12}
          aria-label={label}
          className="pop p-3!"
        >
          <ColorPicker value={value} onChange={onChange} />
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}

const STEPS: Record<string, [number, number]> = {
  ArrowLeft: [-0.02, 0],
  ArrowRight: [0.02, 0],
  ArrowUp: [0, 0.02],
  ArrowDown: [0, -0.02],
};

const clamp = (value: number) => Math.max(0, Math.min(1, value));

function ColorPicker({
  value,
  onChange,
}: {
  value: Rgb;
  onChange: (color: Rgb) => void;
}) {
  const hex = toHex(value);
  const [picked, setPicked] = useState<Hsv>(() => toHsv(value));
  const [text, setText] = useState<string | null>(null);
  // Gray has no hue and black no saturation, so what was picked is kept as
  // long as it still gives the color.
  const [hue, saturation, brightness] =
    toHex(toRgb(picked)) === hex ? picked : toHsv(value);

  function pick(next: Hsv) {
    setPicked(next);
    setText(null);
    onChange(toRgb(next));
  }

  function pickAt(event: PointerEvent<HTMLElement>) {
    if (!event.buttons) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    const box = event.currentTarget.getBoundingClientRect();
    pick([
      hue,
      clamp((event.clientX - box.left) / box.width),
      1 - clamp((event.clientY - box.top) / box.height),
    ]);
  }

  const invalid = text !== null && !parseHex(text);
  return (
    <div className="flex w-62 flex-col gap-2.5">
      <div
        role="slider"
        tabIndex={0}
        aria-label={t('Saturation and brightness')}
        aria-valuenow={Math.round(saturation * 100)}
        aria-valuetext={hex}
        className="sv"
        style={{ '--hue': `hsl(${hue} 100% 50%)` } as CSSProperties}
        onPointerDown={pickAt}
        onPointerMove={pickAt}
        onKeyDown={(event) => {
          const step = STEPS[event.key];
          if (!step) return;
          event.preventDefault();
          pick([hue, clamp(saturation + step[0]), clamp(brightness + step[1])]);
        }}
      >
        <i
          style={{
            left: `${saturation * 100}%`,
            top: `${(1 - brightness) * 100}%`,
            background: hex,
          }}
        />
      </div>
      <input
        type="range"
        aria-label={t('Hue')}
        min={0}
        max={359}
        value={Math.round(hue)}
        className="slider hue"
        onChange={(event) =>
          pick([Number(event.target.value), saturation, brightness])
        }
      />
      <Field
        label={t('Hex color')}
        className="tn"
        value={text ?? hex}
        aria-invalid={invalid}
        onChange={(event) => {
          setText(event.target.value);
          const color = parseHex(event.target.value);
          if (color) onChange(color);
        }}
        onBlur={() => setText(null)}
      />
      {invalid && <p className="small">{t('Enter a color like #78d2ff.')}</p>}
    </div>
  );
}
