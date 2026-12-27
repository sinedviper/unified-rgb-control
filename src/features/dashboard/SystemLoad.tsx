import {
  CircuitBoard,
  Cpu,
  Gpu,
  HardDrive,
  MemoryStick,
  type LucideIcon,
} from 'lucide-react';
import { useEffect, useState } from 'react';
import {
  getDisks,
  getSystemInfo,
  type Disk,
  type MemoryModules,
  type Readings,
  type SystemInfo,
} from '@/services/backend';

function gigabytes(bytes: number) {
  return `${(bytes / 1024 ** 3).toFixed(1)} GB`;
}

/** Such as "2 × 16 GB DDR5-6400". */
function describe({ count, megabytesEach, kind, speed }: MemoryModules) {
  const type = [kind, speed].filter(Boolean).join('-');
  return `${count} × ${megabytesEach / 1024} GB ${type}`.trimEnd();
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

  return (
    <section>
      <div className="flex items-baseline justify-between gap-4">
        <h2 className="text-sm font-medium">System</h2>
        {info?.os && (
          <span className="text-sm text-muted-foreground">{info.os}</span>
        )}
      </div>
      <div className="mt-3 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        <Tile icon={Cpu} title="Processor" detail={info?.cpu}>
          <Load label="Load" value={readings?.cpuLoad} />
          <dl className="mt-4 text-sm">
            <Row
              label="Temperature"
              value={readings?.cpuTemperature}
              unit=" °C"
            />
          </dl>
        </Tile>
        <Tile
          icon={MemoryStick}
          title="Memory"
          detail={
            info?.memory
              .map(({ name }) => name)
              .filter(Boolean)
              .join(', ') || null
          }
        >
          <Load label="In use" value={readings?.memoryLoad} />
          <dl className="mt-4 space-y-1 text-sm">
            {info?.memory.map((modules) => (
              <Row
                key={describe(modules)}
                label="Modules"
                value={describe(modules)}
              />
            ))}
            <Row label="Usable" value={info && gigabytes(info.memoryBytes)} />
          </dl>
        </Tile>
        <Tile
          icon={Gpu}
          title="Graphics card"
          detail={
            info && (info.gpu ?? 'Readings are only available for NVIDIA cards')
          }
        >
          <Load label="Load" value={readings?.gpuLoad} />
          <dl className="mt-4 space-y-1 text-sm">
            <Row
              label="Temperature"
              value={readings?.gpuTemperature}
              unit=" °C"
            />
            <Row
              label={
                info?.gpuMemoryBytes
                  ? `Memory in use, of ${gigabytes(info.gpuMemoryBytes)}`
                  : 'Memory in use'
              }
              value={readings?.gpuMemoryLoad}
              unit="%"
            />
          </dl>
        </Tile>
        <Tile
          icon={CircuitBoard}
          title="Motherboard"
          detail={info?.motherboard}
        >
          <dl className="mt-4 space-y-1 text-sm">
            <Row label="BIOS version" value={info?.bios} />
            {FANS.map(({ sensor, name }) => {
              // Nothing is connected to headers that report 0.
              const speed = readings?.[sensor];
              return speed ? (
                <Row key={sensor} label={name} value={speed} unit=" rpm" />
              ) : null;
            })}
          </dl>
        </Tile>
        {disks.map((disk, index) => (
          <DiskTile key={index} disk={disk} />
        ))}
      </div>
    </section>
  );
}

function DiskTile({ disk }: { disk: Disk }) {
  const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);
  const total = sum(disk.volumes.map((volume) => volume.bytes));
  const used = sum(disk.volumes.map((volume) => volume.usedBytes));
  return (
    <Tile
      icon={HardDrive}
      title={disk.isSsd ? 'SSD' : 'Hard disk'}
      detail={disk.name}
    >
      <Load
        label={`Full, of ${gigabytes(disk.bytes)}`}
        value={total > 0 ? Math.round((used / total) * 100) : null}
      />
      <dl className="mt-4 space-y-1 text-sm">
        <Row label="Temperature" value={disk.temperature} unit=" °C" />
        {disk.volumes.map(({ letter, bytes, usedBytes }) => (
          <Row
            key={letter}
            label={`Free on ${letter}:`}
            value={`${gigabytes(bytes - usedBytes)} of ${gigabytes(bytes)}`}
          />
        ))}
      </dl>
    </Tile>
  );
}

function Tile({
  icon: Icon,
  title,
  detail,
  children,
}: {
  icon: LucideIcon;
  title: string;
  detail: string | null | undefined;
  children: React.ReactNode;
}) {
  return (
    <div className="rounded-xl border bg-card p-5">
      <h3 className="flex items-center gap-2.5 text-sm font-medium">
        <Icon className="size-4 text-muted-foreground" aria-hidden />
        {title}
      </h3>
      <p
        className="mt-1 min-h-5 truncate text-sm text-muted-foreground"
        title={detail ?? undefined}
      >
        {detail}
      </p>
      {children}
    </div>
  );
}

function Load({
  label,
  value = null,
}: {
  label: string;
  value: number | null | undefined;
}) {
  return (
    <div className="mt-4">
      <p className="flex items-baseline gap-2">
        <span className="font-display text-3xl font-semibold tabular-nums">
          {value === null ? '–' : `${value}%`}
        </span>
        <span className="text-sm text-muted-foreground">{label}</span>
      </p>
      <div
        className="mt-3 h-1.5 overflow-hidden rounded-full bg-muted"
        aria-hidden
      >
        <div
          className="h-full rounded-full bg-primary transition-[width] duration-500"
          style={{ width: `${value ?? 0}%` }}
        />
      </div>
    </div>
  );
}

function Row({
  label,
  value = null,
  unit = '',
}: {
  label: string;
  value: number | string | null | undefined;
  unit?: string;
}) {
  return (
    <div className="flex justify-between gap-4">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="shrink-0 tabular-nums">
        {value === null ? '–' : `${value}${unit}`}
      </dd>
    </div>
  );
}
