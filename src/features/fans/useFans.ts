import { useEffect, useState } from 'react';
import { getFans } from '@/services/backend';

const KEY = 'has-fans';

/** Does not change while the app runs, because it depends on the motherboard. */
let answer: Promise<boolean> | null = null;

/** Whether the fans of this PC can be controlled. The last answer at first. */
export function useFans() {
  const [supported, setSupported] = useState(
    () => localStorage.getItem(KEY) !== 'false',
  );

  useEffect(() => {
    let ignore = false;
    answer ??= getFans().then(({ helper }) => helper !== 'unsupported');
    answer.then(
      (known) => {
        localStorage.setItem(KEY, String(known));
        if (!ignore) setSupported(known);
      },
      (reason: unknown) => {
        answer = null;
        console.error(reason);
      },
    );
    return () => {
      ignore = true;
    };
  }, []);

  return supported;
}
