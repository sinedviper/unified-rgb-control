import { useEffect } from 'react';
import {
  getWindowLook,
  onWindowLook,
  type WindowLook,
} from '@/services/backend';

export function showLook({ accent, transparency, glass }: WindowLook) {
  const { dataset, style } = document.documentElement;
  if (transparency) delete dataset.window;
  else dataset.window = 'solid';
  // Would win over the value for a solid window.
  if (transparency) style.setProperty('--glass', String(glass.strength / 100));
  else style.removeProperty('--glass');
  if (accent) {
    style.setProperty('--windows-accent', `rgb(${accent.join(' ')})`);
  } else {
    style.removeProperty('--windows-accent');
  }
}

/** Gives the page the accent color and the transparency of Windows. */
export function useWindowLook() {
  useEffect(() => {
    const failed = (reason: unknown) => console.error(reason);
    const listening = onWindowLook(showLook);
    // After that, so that no change is missed.
    listening.then(getWindowLook).then(showLook).catch(failed);
    return () => {
      listening.then((stop) => stop()).catch(() => undefined);
    };
  }, []);
}
