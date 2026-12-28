import type { ReactNode } from 'react';
import { Choice } from '@/components/ui/choice';
import { ColorButton } from '@/components/ui/color-button';
import { Field as Input } from '@/components/ui/field';
import { Select } from '@/components/ui/select';
import { Slider } from '@/components/ui/slider';
import { Switch } from '@/components/ui/switch';
import type { Layer, Sensor } from '@/services/backend';
import { MAX_TEXT, SENSOR_IDS, SENSORS } from './layers';

const ALIGNMENTS: { value: Layer['align']; label: string }[] = [
  { value: 'left', label: 'Left' },
  { value: 'center', label: 'Center' },
  { value: 'right', label: 'Right' },
];

export function LayerSettings({
  layer,
  onChange,
}: {
  layer: Layer;
  onChange: (changes: Partial<Layer>) => void;
}) {
  const { content } = layer;

  return (
    <div className="space-y-4 text-sm">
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
          <Field label="Label">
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
      <Choice
        legend="Alignment"
        hideLegend
        options={ALIGNMENTS}
        value={layer.align}
        onChange={(align) => onChange({ align })}
      />
      <div className="flex items-center justify-between">
        Bold
        <Switch
          label="Bold"
          checked={layer.bold}
          onChange={(bold) => onChange({ bold })}
        />
      </div>
    </div>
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
