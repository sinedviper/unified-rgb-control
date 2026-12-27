import { cn } from 'cn';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { useDelayed } from '@/features/windows/useDelayed';
import type {
  ActiveEffect,
  Device,
  EffectInfo,
  LightingTarget,
  Rgb,
} from '@/services/backend';
import { deviceKey, useDeviceStore } from '@/stores/deviceStore';
import { parseHex, toHex } from './color';
import { EffectPicker } from './EffectPicker';
import { Palette } from './Palette';
import { SliderRow } from './SliderRow';
import { Swatch } from './Swatch';

const focusRing =
  'outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background';

interface Option {
  key: string;
  label: string;
  isZone: boolean;
  targets: (LightingTarget & { name: string; effects: EffectInfo[] })[];
  effect: ActiveEffect | null;
  color: Rgb | null;
  brightness: number;
}

function buildOptions(devices: Device[]): Option[] {
  const options = devices.flatMap((device): Option[] => {
    const key = deviceKey(device);
    const target = { integrationId: device.integrationId, deviceId: device.id };
    const zones = device.supportsZones
      ? device.zones.filter((zone) => zone.ledCount !== 0)
      : [];
    return [
      {
        key,
        label: device.name,
        isZone: false,
        targets: [
          { ...target, zone: null, name: device.name, effects: device.effects },
        ],
        effect: device.effect,
        color: device.color,
        brightness: device.brightness,
      },
      ...zones.map((zone) => ({
        key: `${key}/${zone.index}`,
        label: zone.name,
        isZone: true,
        targets: [
          {
            ...target,
            zone: zone.index,
            name: zone.name,
            effects: zone.effects,
          },
        ],
        effect: zone.effect,
        color: zone.color,
        brightness: zone.brightness,
      })),
    ];
  });
  const whole = options.filter((option) => !option.isZone);
  const all: Option = {
    key: 'all',
    label: 'All devices',
    isZone: false,
    targets: whole.flatMap((option) => option.targets),
    effect: whole.every((o) => o.effect?.effect === whole[0].effect?.effect)
      ? whole[0]?.effect
      : null,
    color: whole.find((option) => option.color)?.color ?? null,
    brightness: whole[0]?.brightness ?? 100,
  };
  return [all, ...options];
}

export function LightingControls({ devices }: { devices: Device[] }) {
  const { apply, applyErrors } = useDeviceStore();
  const options = buildOptions(devices);
  const [selectedKey, setSelectedKey] = useState('all');
  // Falls back to every device if the selected one has disappeared.
  const selected = options.find((o) => o.key === selectedKey) ?? options[0];

  const [color, setColor] = useState<Rgb>(
    selected.color ?? selected.effect?.color ?? [255, 255, 255],
  );
  const [hexText, setHexText] = useState(() => toHex(color));
  const [brightness, setBrightness] = useState(selected.brightness);
  const [speed, setSpeed] = useState(selected.effect?.speed ?? 50);
  /** Null for a fixed color. */
  const [effect, setEffect] = useState(selected.effect?.effect ?? null);

  const infos = selected.targets.flatMap((target) => target.effects);
  // The same effect can have fewer settings on some devices.
  const chosen = infos.filter((info) => info.effect === effect);
  const isStatic = chosen.length === 0;
  const hasColor = isStatic || chosen.some((info) => info.hasColor);
  const hasBrightness = isStatic || chosen.some((info) => info.hasBrightness);
  const hasSpeed = chosen.some((info) => info.hasSpeed);
  const without = isStatic
    ? []
    : selected.targets
        .filter((t) => t.effects.every((info) => info.effect !== effect))
        .map((t) => t.name);

  const [applyLater, applyNow] = useDelayed(show);

  function show(
    nextEffect: string | null,
    nextColor: Rgb,
    nextBrightness: number,
    nextSpeed: number,
  ) {
    const look = { color: nextColor, brightness: nextBrightness };
    if (nextEffect === null) {
      void apply(selected.targets, { type: 'static', ...look });
      return;
    }
    const able = selected.targets.filter((target) =>
      target.effects.some((info) => info.effect === nextEffect),
    );
    void apply(able, {
      type: 'effect',
      effect: nextEffect,
      ...look,
      speed: nextSpeed,
    });
  }

  function changeEffect(next: string | null) {
    applyNow();
    setEffect(next);
    show(next, color, brightness, speed);
  }

  function change(next: { color?: Rgb; brightness?: number; speed?: number }) {
    const nextColor = next.color ?? color;
    const nextBrightness = next.brightness ?? brightness;
    const nextSpeed = next.speed ?? speed;
    setColor(nextColor);
    setBrightness(nextBrightness);
    setSpeed(nextSpeed);
    // Every change restarts an effect, and some devices store it.
    const run = isStatic ? show : applyLater;
    run(isStatic ? null : effect, nextColor, nextBrightness, nextSpeed);
  }

  function changeColor(next: Rgb) {
    setHexText(toHex(next));
    change({ color: next });
  }

  function select(option: Option) {
    applyNow();
    setSelectedKey(option.key);
    setBrightness(option.brightness);
    setEffect(option.effect?.effect ?? null);
    if (option.effect) setSpeed(option.effect.speed);
    const next = option.color ?? option.effect?.color;
    if (next) {
      setColor(next);
      setHexText(toHex(next));
    }
  }

  return (
    <div className="grid gap-8 md:grid-cols-[minmax(0,17rem)_1fr]">
      <fieldset className="flex flex-col gap-1">
        <legend className="mb-3 text-sm font-medium">Apply to</legend>
        {options.map((option) => (
          <label
            key={option.key}
            className={cn(
              'flex cursor-pointer items-center gap-3 rounded-md px-3 py-2.5 text-sm transition-colors hover:bg-accent/60 has-checked:bg-accent has-focus-visible:ring-2 has-focus-visible:ring-ring',
              option.isZone && 'ml-6 py-2',
            )}
          >
            <input
              type="radio"
              name="target"
              className="accent-primary outline-none"
              checked={option.key === selected.key}
              onChange={() => select(option)}
            />
            <span className="flex-1">{option.label}</span>
            {option.effect ? (
              <span className="text-xs text-muted-foreground">
                {option.effect.name}
              </span>
            ) : (
              option.isZone && option.color && <Swatch color={option.color} />
            )}
          </label>
        ))}
      </fieldset>

      <div className="flex flex-col gap-7 rounded-xl border bg-card p-6">
        <EffectPicker
          infos={infos}
          value={isStatic ? null : effect}
          without={without}
          drawn={selected.targets
            .filter((t) =>
              t.effects.some((i) => i.effect === effect && i.drawnByApp),
            )
            .map((t) => t.name)}
          onChange={changeEffect}
        />

        <div hidden={!hasColor}>
          <h2 className="text-sm font-medium">Color</h2>
          <div className="mt-3 flex items-center gap-3">
            <input
              type="color"
              aria-label="Pick a color"
              value={toHex(color)}
              onChange={(e) => {
                const next = parseHex(e.target.value);
                if (next) changeColor(next);
              }}
              className={cn(
                'h-10 w-16 cursor-pointer rounded-md border bg-transparent p-1',
                focusRing,
              )}
            />
            <input
              aria-label="Hex color"
              aria-invalid={parseHex(hexText) === null}
              value={hexText}
              spellCheck={false}
              onChange={(e) => {
                setHexText(e.target.value);
                const next = parseHex(e.target.value);
                if (next) change({ color: next });
              }}
              onBlur={() => setHexText(toHex(color))}
              className="h-10 w-28 rounded-md border bg-background px-3 text-sm tabular-nums outline-none focus-visible:border-ring aria-invalid:border-destructive"
            />
          </div>
          <Palette current={color} onPick={changeColor} />
        </div>

        {hasBrightness && (
          <SliderRow
            label="Brightness"
            value={brightness}
            onChange={(next) => change({ brightness: next })}
          />
        )}
        {hasSpeed && (
          <SliderRow
            label="Speed"
            value={speed}
            onChange={(next) => change({ speed: next })}
          />
        )}

        <div>
          <Button
            variant="outline"
            onClick={() => {
              applyNow();
              void apply(selected.targets, { type: 'off' });
            }}
          >
            Turn off
          </Button>
        </div>

        {applyErrors.length > 0 && (
          <ul role="alert" className="text-sm text-destructive">
            {applyErrors.map((message) => (
              <li key={message}>{message}</li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
