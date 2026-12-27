import { useEffect } from 'react';
import {
  getWindowLook,
  onWindowLook,
  type WindowLook,
} from '@/services/backend';

function show({ accent, transparency }: WindowLook) {
  const { classList, style } = document.documentElement;
  classList.toggle('glass', transparency);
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
    const listening = onWindowLook(show);
    // After that, so that no change is missed.
    listening.then(getWindowLook).then(show).catch(failed);
    return () => {
      listening.then((stop) => stop()).catch(() => undefined);
    };
  }, []);
}
