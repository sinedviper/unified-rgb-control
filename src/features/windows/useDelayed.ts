import { useCallback, useEffect, useRef } from 'react';

/** Dragging a control produces changes faster than Windows can repaint. */
const DELAY_MS = 500;

/** Runs shortly after the last call, and at once when the page is left. */
export function useDelayed<Args extends unknown[]>(
  action: (...args: Args) => void,
) {
  const latest = useRef(action);
  latest.current = action;
  const waiting = useRef<{ args: Args; timer: number } | null>(null);

  const flush = useCallback(() => {
    if (!waiting.current) return;
    const { args, timer } = waiting.current;
    window.clearTimeout(timer);
    waiting.current = null;
    latest.current(...args);
  }, []);
  useEffect(() => flush, [flush]);

  const call = (...args: Args) => {
    window.clearTimeout(waiting.current?.timer);
    waiting.current = { args, timer: window.setTimeout(flush, DELAY_MS) };
  };
  return [call, flush] as const;
}
