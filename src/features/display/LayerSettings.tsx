import { useId } from 'react';
import { parseHex, toHex } from '@/features/lighting/color';
import type { Layer, Sensor } from '@/services/backend';
import { MAX_TEXT, SENSOR_IDS, SENSORS } from './layers';

const field =
  'h-9 w-full rounded-md border bg-background px-3 text-sm outline-none focus-visible:border-ring';

export function LayerSettings({
  layer,
  onChange,
}: {
  layer: Layer;
  onChange: (changes: Partial<Layer>) => void;
}) {
  const id = useId();
  const { content } = layer;

  return (
    <div className="space-y-4 text-sm">
      {content.type === 'text' ? (
        <Field id={`${id}-text`} label="Text">
          <input
            id={`${id}-text`}
            maxLength={MAX_TEXT}
            value={content.text}
            onChange={(event) =>
              onChange({ content: { ...content, text: event.target.value } })
            }
            className={field}
          />
        </Field>
      ) : (
        <>
          <Field id={`${id}-sensor`} label="Reading">
            <select
              id={`${id}-sensor`}
              value={content.sensor}
              onChange={(event) => {
                const sensor = event.target.value as Sensor;
                // Keeps a label the user wrote.
                const isDefault =
                  content.label === SENSORS[content.sensor].label;
                const label = isDefault ? SENSORS[sensor].label : content.label;
                onChange({ content: { ...content, sensor, label } });
              }}
              className={field}
            >
              {SENSOR_IDS.map((sensor) => (
                <option key={sensor} value={sensor}>
                  {SENSORS[sensor].name}
                </option>
              ))}
            </select>
          </Field>
          <Field id={`${id}-label`} label="Label">
            <input
              id={`${id}-label`}
              maxLength={MAX_TEXT}
              value={content.label}
              placeholder="No label"
              onChange={(event) =>
                onChange({ content: { ...content, label: event.target.value } })
              }
              className={field}
            />
          </Field>
        </>
      )}

      <Field
        id={`${id}-size`}
        label="Size"
        value={`${Math.round(layer.size * 100)}%`}
      >
        <input
          id={`${id}-size`}
          type="range"
          min={0.04}
          max={0.6}
          step={0.01}
          value={layer.size}
          onChange={(event) => onChange({ size: Number(event.target.value) })}
          className="w-full cursor-pointer accent-primary"
        />
      </Field>

      <div className="flex items-end gap-4">
        <Field id={`${id}-color`} label="Color">
          <input
            id={`${id}-color`}
            type="color"
            value={toHex(layer.color)}
            onChange={(event) => {
              const color = parseHex(event.target.value);
              if (color) onChange({ color });
            }}
            className="h-9 w-14 cursor-pointer rounded-md border bg-background p-1"
          />
        </Field>
        <div className="flex-1">
          <Field id={`${id}-align`} label="Alignment">
            <select
              id={`${id}-align`}
              value={layer.align}
              onChange={(event) =>
                onChange({ align: event.target.value as Layer['align'] })
              }
              className={field}
            >
              <option value="left">Left</option>
              <option value="center">Center</option>
              <option value="right">Right</option>
            </select>
          </Field>
        </div>
      </div>

      <label className="flex cursor-pointer items-center gap-2">
        <input
          type="checkbox"
          checked={layer.bold}
          onChange={(event) => onChange({ bold: event.target.checked })}
          className="size-4 accent-primary"
        />
        Bold
      </label>
    </div>
  );
}

function Field({
  id,
  label,
  value,
  children,
}: {
  id: string;
  label: string;
  value?: string;
  children: React.ReactNode;
}) {
  return (
    <div>
      <div className="mb-1.5 flex justify-between text-muted-foreground">
        <label htmlFor={id}>{label}</label>
        {value && <span className="tabular-nums">{value}</span>}
      </div>
      {children}
    </div>
  );
}
