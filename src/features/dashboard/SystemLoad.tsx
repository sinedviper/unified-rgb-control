import {
  CircuitBoard,
  Cpu,
  Gpu,
  HardDrive,
  MemoryStick,
  type LucideIcon,
} from 'lucide-react';
import { Fragment, useEffect, useState, type ReactNode } from 'react';
import { Link } from 'react-router';
import { formatNumber, t, tName } from '@/i18n';
import {
  getDisks,
  getFans,
  getSystemInfo,
  type Disk,
  type Readings,
  type SystemInfo,
} from '@/services/backend';

function gigabytes(bytes: number) {
  return t('{number} GB', { number: formatNumber(bytes / 1024 ** 3, 1) });
}

/**
 * The size of a disk, and a part of it in the same unit if there is one.
 * Short enough for the narrowest tile.
 */
function diskSize(bytes: number, part?: number) {
  const isTerabytes = bytes >= 1024 ** 4;
  const unit = isTerabytes ? 1024 ** 4 : 1024 ** 3;
  const digits = !isTerabytes && bytes >= 100 * unit ? 0 : 1;
  const number = formatNumber(bytes / unit, digits);
  const size = isTerabytes
    ? t('{number} TB', { number })
    : t('{number} GB', { number });
  if (part === undefined) return size;
  return t('{free} of {size}', {
    free: formatNumber(part / unit, digits),
    size,
  });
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
  const hasFans = useFans();
  /** The temperature needs a permission that was not given yet. */
  const [needsHelper, setNeedsHelper] = useState(false);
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

  useEffect(() => {
    let ignore = false;
    getFans().then(
      ({ helper }) => !ignore && setNeedsHelper(helper === 'missing'),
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
  // Both come from the same program, so without it there is no temperature.
  const noTemperature =
    (!hasFans || needsHelper) && readings?.cpuTemperature == null;
  const percent = (value: number | null | undefined) =>
    value == null ? null : `${value}%`;

  return (
    <section aria-label={t('System')} className="card metrics">
      <Metric
        icon={Cpu}
        title={t('Processor')}
        name={info?.cpu}
        value={
          (noTemperature ? readings?.cpuLoad : readings?.cpuTemperature) ?? null
        }
        unit={noTemperature ? '%' : '°C'}
        caption={noTemperature ? t('in use') : undefined}
        meter={readings?.cpuLoad}
        rows={
          !noTemperature
            ? [[t('Load'), percent(readings?.cpuLoad)]]
            : needsHelper
              ? [
                  [
                    t('Temperature'),
                    <Link key="allow" to="/fans" className="underline">
                      {t('Allow on the Fans page')}
                    </Link>,
                  ],
                ]
              : []
        }
      />
      <Metric
        icon={Gpu}
        title={t('Graphics card')}
        name={
          info &&
          (info.gpu ?? t('Readings are only available for NVIDIA cards'))
        }
        value={readings?.gpuTemperature ?? null}
        unit="°C"
        meter={readings?.gpuLoad}
        rows={[
          [t('Load'), percent(readings?.gpuLoad)],
          [
            info?.gpuMemoryBytes
              ? t('Memory, of {size}', { size: gigabytes(info.gpuMemoryBytes) })
              : t('Memory'),
            percent(readings?.gpuMemoryLoad),
          ],
        ]}
      />
      <Metric
        icon={MemoryStick}
        title={t('Memory')}
        name={info?.memory
          .map(({ name }) => name)
          .filter(Boolean)
          .join(', ')}
        value={readings?.memoryLoad ?? null}
        unit="%"
        caption={t('in use')}
        meter={readings?.memoryLoad}
        rows={[
          ...(info?.memory ?? []).map((modules): Row => [
            t('{number} GB', {
              number: `${modules.count} × ${modules.megabytesEach / 1024}`,
            }),
            [modules.kind, modules.speed].filter(Boolean).join('-') || null,
          ]),
          [t('Usable'), info && gigabytes(info.memoryBytes)],
        ]}
      />
      {disks.map((disk, index) => (
        <DiskMetric key={index} disk={disk} temperature={temperature} />
      ))}
      <Metric
        icon={CircuitBoard}
        title={t('Motherboard')}
        name={info?.motherboard}
        rows={[
          ['BIOS', info?.bios ?? null],
          ...FANS.flatMap(({ sensor, name }): Row[] => {
            // Nothing is connected to headers that report 0.
            const speed = readings?.[sensor];
            return speed ? [[tName(name), t('{speed} rpm', { speed })]] : [];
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
      title={disk.isSsd ? 'SSD' : t('Hard disk')}
      name={disk.name}
      value={full}
      unit="%"
      caption={t('of {size}', { size: diskSize(disk.bytes) })}
      meter={full}
      rows={[
        ...disk.volumes.map(({ letter, bytes, usedBytes }): Row => [
          t('{letter}: free', { letter }),
          diskSize(bytes, bytes - usedBytes),
        ]),
        [t('Temperature'), temperature(disk.temperature)],
      ]}
    />
  );
}

/** A name and what is known about it. */
type Row = [string, ReactNode];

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
import { useFans } from '@/features/fans/useFans';
