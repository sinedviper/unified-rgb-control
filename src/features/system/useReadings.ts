import { useEffect, useState } from 'react';
import {
  getReadings,
  isWindowVisible,
  type Readings,
} from '@/services/backend';

const INTERVAL_MS = 1500;

/** Load and temperature of the PC, updated while the window is visible. */
export function useReadings() {
  const [readings, setReadings] = useState<Readings | null>(null);
  useEffect(() => {
    let timer: number | undefined;
    let stopped = false;
    async function poll() {
      if (await isWindowVisible()) {
        const next = await getReadings().catch(() => null);
        if (!stopped) setReadings(next);
      }
      if (!stopped) timer = window.setTimeout(poll, INTERVAL_MS);
    }
    void poll();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
  }, []);
  return readings;
}
