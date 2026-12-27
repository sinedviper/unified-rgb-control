import { Cpu, Gpu, MemoryStick, type LucideIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import {
  getSystemInfo,
  type Readings,
  type SystemInfo,
} from '@/services/backend';

function gigabytes(bytes: number) {
  return `${(bytes / 1024 ** 3).toFixed(1)} GB`;
}

export function SystemLoad({ readings }: { readings: Readings | null }) {
  const [info, setInfo] = useState<SystemInfo | null>(null);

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

  return (
    <section>
      <div className="flex items-baseline justify-between gap-4">
        <h2 className="text-sm font-medium">System</h2>
        {info?.os && (
          <span className="text-sm text-muted-foreground">{info.os}</span>
        )}
      </div>
      <div className="mt-3 grid gap-4 md:grid-cols-3">
        <Tile icon={Cpu} title="Processor" detail={info?.cpu}>
          <Load label="Load" value={readings?.cpuLoad} />
        </Tile>
        <Tile
          icon={MemoryStick}
          title="Memory"
          detail={info && `${gigabytes(info.memoryBytes)} usable`}
        >
          <Load label="In use" value={readings?.memoryLoad} />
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
      </div>
    </section>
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
  unit,
}: {
  label: string;
  value: number | null | undefined;
  unit: string;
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
