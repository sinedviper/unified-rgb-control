import type { Device, DeviceKind } from '@/services/backend';

const KEY = 'known-devices';

type Known = Record<string, { kind: DeviceKind; vendor: string }>;

/** Those that are often asleep, before they were seen for the first time. */
const SLEEPERS: Known = {
  'PRO 2 LIGHTSPEED': { kind: 'mouse', vendor: 'Logitech' },
  'Air75 V3': { kind: 'keyboard', vendor: 'NuPhy' },
};

function read(): Known {
  try {
    const seen = JSON.parse(localStorage.getItem(KEY) ?? '{}') as Known;
    return { ...SLEEPERS, ...seen };
  } catch {
    return SLEEPERS;
  }
}

let known = read();

/** Themes only know the names of devices, also of those that are asleep. */
export function rememberDevices(devices: Device[]) {
  const next = { ...known };
  for (const { name, kind, vendor } of devices) next[name] = { kind, vendor };
  if (JSON.stringify(next) === JSON.stringify(known)) return;
  known = next;
  localStorage.setItem(KEY, JSON.stringify(next));
}

export function recallDevice(name: string) {
  return known[name] ?? null;
}
