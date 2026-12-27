import { cn } from 'cn';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import type { Device, LightingTarget, Rgb } from '@/services/backend';
import { deviceKey, useDeviceStore } from '@/stores/deviceStore';
import { parseHex, toHex } from './color';
import { Swatch } from './Swatch';

const PRESETS: { name: string; color: Rgb }[] = [
  { name: 'White', color: [255, 255, 255] },
  { name: 'Ice blue', color: [120, 210, 255] },
  { name: 'Blue', color: [0, 60, 255] },
  { name: 'Purple', color: [140, 0, 255] },
  { name: 'Red', color: [255, 0, 0] },
  { name: 'Orange', color: [255, 90, 0] },
  { name: 'Green', color: [0, 255, 60] },
];

const focusRing =
  'outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background';

interface Option {
  key: string;
  label: string;
  isZone: boolean;
  targets: LightingTarget[];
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
        targets: [{ ...target, zone: null }],
        color: device.color,
        brightness: device.brightness,
      },
      ...zones.map((zone) => ({
        key: `${key}/${zone.index}`,
        label: zone.name,
        isZone: true,
        targets: [{ ...target, zone: zone.index }],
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

  const [color, setColor] = useState<Rgb>(selected.color ?? [255, 255, 255]);
  const [hexText, setHexText] = useState(() => toHex(color));
  const [brightness, setBrightness] = useState(selected.brightness);

  function applyStatic(nextColor: Rgb, nextBrightness: number) {
    void apply(selected.targets, {
      type: 'static',
      color: nextColor,
      brightness: nextBrightness,
    });
  }

  function changeColor(next: Rgb) {
    setColor(next);
    setHexText(toHex(next));
    applyStatic(next, brightness);
  }

  function select(option: Option) {
    setSelectedKey(option.key);
    setBrightness(option.brightness);
    if (option.color) {
      setColor(option.color);
      setHexText(toHex(option.color));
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
            {option.isZone && option.color && <Swatch color={option.color} />}
          </label>
        ))}
      </fieldset>

      <div className="flex flex-col gap-7 rounded-xl border bg-card p-6">
        <div>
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
                if (next) {
                  setColor(next);
                  applyStatic(next, brightness);
                }
              }}
              onBlur={() => setHexText(toHex(color))}
              className="h-10 w-28 rounded-md border bg-background px-3 text-sm tabular-nums outline-none focus-visible:border-ring aria-invalid:border-destructive"
            />
          </div>
          <div className="mt-4 flex flex-wrap gap-2.5">
            {PRESETS.map((preset) => (
              <button
                key={preset.name}
                type="button"
                title={preset.name}
                aria-label={preset.name}
                onClick={() => changeColor(preset.color)}
                style={{ backgroundColor: toHex(preset.color) }}
                className={cn(
                  'size-8 cursor-pointer rounded-full transition-transform hover:scale-110',
                  focusRing,
                )}
              />
            ))}
          </div>
        </div>

        <div>
          <div className="flex justify-between text-sm">
            <label htmlFor="brightness" className="font-medium">
              Brightness
            </label>
            <span className="text-muted-foreground tabular-nums">
              {brightness}%
            </span>
          </div>
          <input
            id="brightness"
            type="range"
            min={0}
            max={100}
            value={brightness}
            onChange={(e) => {
              const next = Number(e.target.value);
              setBrightness(next);
              applyStatic(color, next);
            }}
            className="mt-3 w-full cursor-pointer accent-primary"
          />
        </div>

        <div>
          <Button
            variant="outline"
            onClick={() => void apply(selected.targets, { type: 'off' })}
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
