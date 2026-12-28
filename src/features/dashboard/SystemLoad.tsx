import {
  CircuitBoard,
  Cpu,
  Gpu,
  HardDrive,
  MemoryStick,
  type LucideIcon,
} from 'lucide-react';
import { Fragment, useEffect, useState } from 'react';
import {
  getDisks,
  getSystemInfo,
  type Disk,
  type Readings,
  type SystemInfo,
} from '@/services/backend';

function gigabytes(bytes: number) {
  return `${(bytes / 1024 ** 3).toFixed(1)} GB`;
}

const FANS = [
  { sensor: 'pump', name: 'Pump' },
  { sensor: 'cpuFan', name: 'CPU Fan 1' },
  { sensor: 'sysFan1', name: 'SYS Fan 1' },
  { sensor: 'sysFan2', name: 'SYS Fan 2' },
  { sensor: 'sysFan3', name: 'SYS Fan 3' },
] as const;

export function SystemLoad({ readings }: { readings: Readings | null }) {
  const [info, setInfo] = useState<SystemInfo | null>(null);
  const [disks, setDisks] = useState<Disk[]>([]);

  useEffect(() => {
    let ignore = false;
    getSystemInfo().then(
      (loaded) => !ignore && setInfo(loaded),
      (reason: unknown) => console.error(reason),
    );
    return () => {
      ignore = true;
    };
  }, []);

  // Together with the readings, which stop while the window is hidden.
  useEffect(() => {
    let ignore = false;
    getDisks().then(
      (loaded) => !ignore && setDisks(loaded),
      (reason: unknown) => console.error(reason),
    );
    return () => {
      ignore = true;
    };
  }, [readings]);

  const temperature = (value: number | null | undefined) =>
    value == null ? null : `${value} °C`;
  const percent = (value: number | null | undefined) =>
    value == null ? null : `${value}%`;

  return (
    <section aria-label="System" className="card metrics">
      <Metric
        icon={Cpu}
        title="Processor"
        name={info?.cpu}
        value={readings?.cpuTemperature ?? null}
        unit="°C"
        meter={readings?.cpuLoad}
        rows={[['Load', percent(readings?.cpuLoad)]]}
      />
      <Metric
        icon={Gpu}
        title="Graphics card"
        name={
          info && (info.gpu ?? 'Readings are only available for NVIDIA cards')
        }
        value={readings?.gpuTemperature ?? null}
        unit="°C"
        meter={readings?.gpuLoad}
        rows={[
          ['Load', percent(readings?.gpuLoad)],
          [
            info?.gpuMemoryBytes
              ? `Memory, of ${gigabytes(info.gpuMemoryBytes)}`
              : 'Memory',
            percent(readings?.gpuMemoryLoad),
          ],
        ]}
      />
      <Metric
        icon={MemoryStick}
        title="Memory"
        name={info?.memory
          .map(({ name }) => name)
          .filter(Boolean)
          .join(', ')}
        value={readings?.memoryLoad ?? null}
        unit="%"
        caption="in use"
        meter={readings?.memoryLoad}
        rows={[
          ...(info?.memory ?? []).map((modules): Row => [
            `${modules.count} × ${modules.megabytesEach / 1024} GB`,
            [modules.kind, modules.speed].filter(Boolean).join('-') || null,
          ]),
          ['Usable', info && gigabytes(info.memoryBytes)],
        ]}
      />
      {disks.map((disk, index) => (
        <DiskMetric key={index} disk={disk} temperature={temperature} />
      ))}
      <Metric
        icon={CircuitBoard}
        title="Motherboard"
        name={info?.motherboard}
        rows={[
          ['BIOS', info?.bios ?? null],
          ...FANS.flatMap(({ sensor, name }): Row[] => {
            // Nothing is connected to headers that report 0.
            const speed = readings?.[sensor];
            return speed ? [[name, `${speed} rpm`]] : [];
          }),
        ]}
      />
    </section>
  );
}

function DiskMetric({
  disk,
  temperature,
}: {
  disk: Disk;
  temperature: (value: number | null) => string | null;
}) {
  const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);
  const total = sum(disk.volumes.map((volume) => volume.bytes));
  const used = sum(disk.volumes.map((volume) => volume.usedBytes));
  const full = total > 0 ? Math.round((used / total) * 100) : null;
  return (
    <Metric
      icon={HardDrive}
      title={disk.isSsd ? 'SSD' : 'Hard disk'}
      name={disk.name}
      value={full}
      unit="%"
      caption={`of ${gigabytes(disk.bytes)}`}
      meter={full}
      rows={[
        ...disk.volumes.map(({ letter, bytes, usedBytes }): Row => [
          `${letter}: free`,
          `${gigabytes(bytes - usedBytes).replace(' GB', '')} of ${gigabytes(bytes)}`,
        ]),
        ['Temperature', temperature(disk.temperature)],
      ]}
    />
  );
}

/** A name and what is known about it. */
type Row = [string, string | null];

function Metric({
  icon: Icon,
  title,
  name,
  value,
  unit,
  caption,
  meter,
  rows,
}: {
  icon: LucideIcon;
  title: string;
  name: string | null | undefined;
  /** Null if it is unknown, left out if there is none. */
  value?: number | null;
  unit?: string;
  caption?: string;
  /** Share of a whole, in percent. */
  meter?: number | null;
  rows: Row[];
}) {
  return (
    <div className="metric">
      <h2 className="flex items-center gap-2">
        <Icon className="ic" aria-hidden />
        <span className="lab">{title}</span>
      </h2>
      <p className="cap muted nm" title={name ?? undefined}>
        {name}
      </p>
      {value !== undefined && (
        <p className="tn mt-1.5">
          <span className="n">{value ?? '–'}</span>
          <span className="muted">
            {value !== null && ` ${unit}`}{' '}
            <span className="small">{caption}</span>
          </span>
        </p>
      )}
      {meter != null && (
        <div className="meter" aria-hidden>
          <i style={{ width: `${meter}%` }} />
        </div>
      )}
      <dl className="tn">
        {rows.map(([label, text]) => (
          <Fragment key={label}>
            <dt>{label}</dt>
            <dd>{text ?? '–'}</dd>
          </Fragment>
        ))}
      </dl>
    </div>
  );
}
