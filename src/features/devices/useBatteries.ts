import { useEffect, useState } from 'react';
import {
  getBatteries,
  isWindowVisible,
  type DeviceBattery,
} from '@/services/backend';

/** Soon enough to see that a cable was plugged in. */
const INTERVAL_MS = 4000;

/** Updated while the window is visible. */
export function useBatteries() {
  const [batteries, setBatteries] = useState<DeviceBattery[]>([]);
  useEffect(() => {
    let timer: number | undefined;
    let stopped = false;
    async function poll() {
      if (await isWindowVisible()) {
        const next = await getBatteries().catch(() => []);
        if (!stopped) setBatteries(next);
      }
      if (!stopped) timer = window.setTimeout(poll, INTERVAL_MS);
    }
    void poll();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
  }, []);
  return batteries;
}
