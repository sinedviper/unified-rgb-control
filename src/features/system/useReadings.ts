import { useEffect, useState } from 'react';
import {
  getReadings,
  isWindowVisible,
  type Readings,
} from '@/services/backend';

const INTERVAL_MS = 1500;
/** The sensors of the motherboard need a moment to start. */
const STARTING_MS = 500;
const STARTING_POLLS = 10;

/**
 * Load and temperature of the PC, updated while the window is visible. Starts
 * again without the old values when `opened` changes.
 */
export function useReadings(opened = 0) {
  const [readings, setReadings] = useState<Readings | null>(null);
  useEffect(() => {
    let timer: number | undefined;
    let stopped = false;
    let polls = 0;
    setReadings(null);
    async function poll() {
      let wait = INTERVAL_MS;
      // The panel is not visible yet when it asks for the first time.
      if (polls === 0 || (await isWindowVisible())) {
        polls += 1;
        const next = await getReadings().catch(() => null);
        if (!stopped) setReadings(next);
        if (next?.cpuTemperature == null && polls < STARTING_POLLS) {
          wait = STARTING_MS;
        }
      }
      if (!stopped) timer = window.setTimeout(poll, wait);
    }
    void poll();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
  }, [opened]);
  return readings;
}
