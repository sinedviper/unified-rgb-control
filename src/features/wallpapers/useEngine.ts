import { useEffect, useState } from 'react';
import { hasWallpaperEngine } from '@/services/backend';

/** The last answer, so that nothing jumps when a page is opened again. */
let known = true;

/** Whether Wallpaper Engine is installed. True until that is known. */
export function useEngine() {
  const [installed, setInstalled] = useState(known);

  useEffect(() => {
    const check = () =>
      hasWallpaperEngine().then(
        (answer) => {
          known = answer;
          setInstalled(answer);
        },
        (reason: unknown) => console.error(reason),
      );
    void check();
    // The user may have installed it meanwhile.
    window.addEventListener('focus', check);
    return () => window.removeEventListener('focus', check);
  }, []);

  return installed;
}
