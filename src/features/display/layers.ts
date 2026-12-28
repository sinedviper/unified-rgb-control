import { t, tName } from '@/i18n';
import type { Layer, LayerContent, Readings, Sensor } from '@/services/backend';

export const MAX_LAYERS = 20;
export const MAX_TEXT = 60;

export const SENSORS: Record<
  Sensor,
  { name: string; label: string; unit: string }
> = {
  cpuLoad: { name: 'CPU load', label: 'CPU', unit: '%' },
  cpuTemperature: { name: 'CPU temperature', label: 'CPU', unit: '°C' },
  memoryLoad: { name: 'RAM usage', label: 'RAM', unit: '%' },
  gpuLoad: { name: 'GPU load', label: 'GPU', unit: '%' },
  gpuTemperature: { name: 'GPU temperature', label: 'GPU', unit: '°C' },
  gpuMemoryLoad: { name: 'GPU memory usage', label: 'VRAM', unit: '%' },
  diskLoad: { name: 'Disk usage', label: 'SSD', unit: '%' },
  diskTemperature: { name: 'Disk temperature', label: 'SSD', unit: '°C' },
  pump: { name: 'Pump speed', label: 'Pump', unit: ' rpm' },
  cpuFan: { name: 'CPU Fan 1 speed', label: 'Fan', unit: ' rpm' },
  sysFan1: { name: 'SYS Fan 1 speed', label: 'Fan', unit: ' rpm' },
  sysFan2: { name: 'SYS Fan 2 speed', label: 'Fan', unit: ' rpm' },
  sysFan3: { name: 'SYS Fan 3 speed', label: 'Fan', unit: ' rpm' },
};

export const SENSOR_IDS = Object.keys(SENSORS) as Sensor[];

/** The same text that src-tauri/src/overlay.rs draws. */
export function layerText({ content }: Layer, readings: Readings | null) {
  if (content.type === 'text') return content.text;
  const value = readings?.[content.sensor] ?? null;
  const shown =
    value === null ? '–' : `${value}${SENSORS[content.sensor].unit}`;
  return `${content.label} ${shown}`.trimStart();
}

export function layerName({ content }: Layer) {
  return content.type === 'text'
    ? content.text.trim() || t('Empty text')
    : tName(SENSORS[content.sensor].name);
}

export function newLayer(layers: Layer[], content: LayerContent): Layer {
  return {
    id: Math.max(0, ...layers.map((layer) => layer.id)) + 1,
    content,
    x: 0.5,
    // Below the previous one, so that new layers do not cover each other.
    y: 0.2 + (layers.length % 4) * 0.2,
    size: 0.14,
    color: [255, 255, 255],
    bold: true,
    align: 'center',
  };
}
