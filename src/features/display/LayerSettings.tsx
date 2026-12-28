import {
  AlignCenter,
  AlignLeft,
  AlignRight,
  Bold,
  Trash2,
  type LucideIcon,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { ColorButton } from '@/components/ui/color-button';
import { Field as Input } from '@/components/ui/field';
import { Select } from '@/components/ui/select';
import { Slider } from '@/components/ui/slider';
import type { DisplaySize, Layer, Sensor } from '@/services/backend';
import { MAX_TEXT, SENSOR_IDS, SENSORS } from './layers';

const ALIGNMENTS: {
  value: Layer['align'];
  label: string;
  icon: LucideIcon;
}[] = [
  { value: 'left', label: 'Align left', icon: AlignLeft },
  { value: 'center', label: 'Align center', icon: AlignCenter },
  { value: 'right', label: 'Align right', icon: AlignRight },
];

export function LayerSettings({
  layer,
  display,
  onChange,
  onDelete,
}: {
  layer: Layer;
  display: DisplaySize;
  onChange: (changes: Partial<Layer>) => void;
  onDelete: () => void;
}) {
  const { content } = layer;

  return (
    <>
      <h2 className="lab">{content.type === 'text' ? 'Text' : 'Reading'}</h2>
      {content.type === 'text' ? (
        <Field label="Text">
          <Input
            label="Text"
            className="w-full"
            maxLength={MAX_TEXT}
            value={content.text}
            onChange={(event) =>
              onChange({ content: { ...content, text: event.target.value } })
            }
          />
          <p className="cap muted mt-1">
            {content.text.length} of {MAX_TEXT} characters
          </p>
        </Field>
      ) : (
        <>
          <Field label="Reading">
            <Select
              label="Reading"
              className="w-full"
              value={content.sensor}
              options={SENSOR_IDS.map((sensor) => ({
                value: sensor,
                label: SENSORS[sensor].name,
              }))}
              onChange={(value) => {
                const sensor = value as Sensor;
                // Keeps a label the user wrote.
                const isDefault =
                  content.label === SENSORS[content.sensor].label;
                const label = isDefault ? SENSORS[sensor].label : content.label;
                onChange({ content: { ...content, sensor, label } });
              }}
            />
          </Field>
          <Field label="Label in front">
            <Input
              label="Label"
              className="w-full"
              maxLength={MAX_TEXT}
              value={content.label}
              placeholder="No label"
              onChange={(event) =>
                onChange({ content: { ...content, label: event.target.value } })
              }
            />
          </Field>
        </>
      )}

      <Slider
        label="Size"
        min={4}
        max={60}
        value={Math.round(layer.size * 100)}
        onChange={(size) => onChange({ size: size / 100 })}
      />

      <Field label="Color">
        <ColorButton
          className="w-full"
          value={layer.color}
          onChange={(color) => onChange({ color })}
        />
      </Field>
      <div className="flex items-center justify-between gap-2">
        <fieldset className="seg">
          <legend className="sr-only">Alignment</legend>
          {ALIGNMENTS.map(({ value, label, icon: Icon }) => (
            <label key={value} className="px-2" title={label}>
              <input
                type="radio"
                name="align"
                aria-label={label}
                className="sr-only"
                checked={layer.align === value}
                onChange={() => onChange({ align: value })}
              />
              <Icon aria-hidden />
            </label>
          ))}
        </fieldset>
        <div className="seg">
          <label className="px-2" title="Bold">
            <input
              type="checkbox"
              aria-label="Bold"
              className="sr-only"
              checked={layer.bold}
              onChange={(event) => onChange({ bold: event.target.checked })}
            />
            <Bold aria-hidden />
          </label>
        </div>
      </div>
      <p className="cap muted tn">
        Position {Math.round(layer.x * display.width)},{' '}
        {Math.round(layer.y * display.height)}. Drag it, or use the arrow keys.
        Shift moves 10 pixels.
      </p>
      <Button variant="outline" onClick={onDelete}>
        <Trash2 />
        Delete layer
      </Button>
    </>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div>
      <p className="small muted mb-1.5">{label}</p>
      {children}
    </div>
  );
}
