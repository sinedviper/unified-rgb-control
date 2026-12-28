import { useEffect, useRef, useState } from 'react';
import {
  getMouse,
  isWindowVisible,
  setMouse,
  type MouseSettings,
  type MouseView,
} from '@/services/backend';

/** Short enough to show each press of a button. */
const REFRESH_INTERVAL_MS = 250;
/** Until the mouse has taken a change, the old state would flash up. */
const SETTLE_MS = 700;

export function useMouse() {
  const [view, setView] = useState<MouseView | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** Ends by itself, because the mouse is read again and again. */
  const [readError, setReadError] = useState<string | null>(null);
  const changes = useRef(0);
  const settled = useRef(0);

  useEffect(() => {
    let timer: number | undefined;
    let stopped = false;
    async function poll() {
      const before = changes.current;
      try {
        if (await isWindowVisible()) {
          const next = await getMouse();
          const isCurrent =
            before === changes.current && Date.now() > settled.current;
          if (!stopped) setReadError(null);
          if (!stopped && isCurrent) setView(next);
        }
      } catch (reason) {
        if (!stopped) setReadError(String(reason));
      }
      if (!stopped) timer = window.setTimeout(poll, REFRESH_INTERVAL_MS);
    }
    void poll();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
  }, []);

  async function change(settings: MouseSettings | null) {
    changes.current += 1;
    settled.current = Date.now() + SETTLE_MS;
    setError(null);
    setView(
      (current) =>
        current && {
          ...current,
          settings,
          level: settings?.level ?? 0,
        },
    );
    try {
      await setMouse(settings);
    } catch (reason) {
      setError(String(reason));
    }
  }

  return { view, error: error ?? readError, change };
}
