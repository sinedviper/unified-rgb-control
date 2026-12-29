import type { Device, DeviceKind, Integration } from '@/services/backend';

const DEVICES = 'known-devices';
const INTEGRATIONS = 'known-integrations';

type Known = Record<string, { kind: DeviceKind; vendor: string }>;

function read<T>(key: string, empty: T): T {
  try {
    return (JSON.parse(localStorage.getItem(key) ?? 'null') as T) ?? empty;
  } catch {
    return empty;
  }
}

let devices = read<Known>(DEVICES, {});
let integrations = read<string[]>(INTEGRATIONS, []);

/** What was seen on this PC. Themes can come from another one. */
export function remember(seen: Device[], connections: Integration[]) {
  const nextDevices = { ...devices };
  for (const { name, kind, vendor } of seen) {
    nextDevices[name] = { kind, vendor };
  }
  if (JSON.stringify(nextDevices) !== JSON.stringify(devices)) {
    devices = nextDevices;
    localStorage.setItem(DEVICES, JSON.stringify(devices));
  }
  const nextIntegrations = new Set([
    ...integrations,
    ...connections
      .filter(({ state }) => state !== 'disconnected')
      .map(({ id }) => id),
  ]);
  if (nextIntegrations.size !== integrations.length) {
    integrations = [...nextIntegrations];
    localStorage.setItem(INTEGRATIONS, JSON.stringify(integrations));
  }
}

/** Null for a device that was never connected to this PC. */
export function recallDevice(name: string) {
  return devices[name] ?? null;
}

/** OpenRGB is a program that can be added on every PC. */
export function belongsHere({ id }: Integration) {
  return id === 'openrgb' || integrations.includes(id);
}

/** Without devices that only the PC has where a theme was made. */
export function ownProblems(problems: string[], lights: string[]) {
  const foreign = lights
    .filter((name) => !recallDevice(name))
    .map((name) => `${name} is not connected`);
  return problems.filter((problem) => !foreign.includes(problem));
}
