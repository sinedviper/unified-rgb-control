import { useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { getEngineWallpapers, type EngineWallpaper } from '@/services/backend';

type State = 'loading' | 'notRunning' | { error: string } | EngineWallpaper[];

export function EngineDialog({
  onClose,
  onChoose,
}: {
  onClose: () => void;
  onChoose: (file: string) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [state, setState] = useState<State>('loading');

  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
    let ignore = false;
    getEngineWallpapers().then(
      (found) =>
        !ignore && setState(found?.filter((w) => !w.hidden) ?? 'notRunning'),
      (reason: unknown) => !ignore && setState({ error: String(reason) }),
    );
    return () => {
      ignore = true;
    };
  }, []);

  return (
    <dialog
      ref={dialog}
      onClose={onClose}
      aria-label="Choose a Wallpaper Engine wallpaper"
      className="m-auto w-[min(52rem,92vw)] rounded-xl border bg-popover p-6 text-foreground backdrop:bg-black/70"
    >
      <h2 className="text-base font-semibold">Wallpaper Engine</h2>
      <p className="mt-1 mb-4 text-sm text-muted-foreground" role="status">
        {state === 'loading'
          ? 'Reading your wallpapers…'
          : state === 'notRunning'
            ? 'Wallpaper Engine is not running. Start it and open this list again.'
            : 'error' in state
              ? state.error
              : 'Wallpapers installed on this PC. Wallpaper Engine has to be running when the profile is applied.'}
      </p>
      {Array.isArray(state) && (
        <ul className="grid max-h-[55vh] grid-cols-2 gap-3 overflow-y-auto p-1 sm:grid-cols-3">
          {state.map(({ file, title, preview }) => (
            <li key={file}>
              <button
                type="button"
                onClick={() => onChoose(file)}
                className="w-full cursor-pointer overflow-hidden rounded-md border text-left text-sm transition-colors outline-none hover:border-primary focus-visible:ring-2 focus-visible:ring-ring"
              >
                {preview ? (
                  <img
                    src={preview}
                    alt=""
                    className="aspect-video w-full object-cover"
                  />
                ) : (
                  <span className="block aspect-video bg-background" />
                )}
                <span className="block truncate px-2.5 py-2" title={title}>
                  {title}
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
      <div className="mt-6 flex justify-end">
        <Button variant="ghost" onClick={onClose}>
          Cancel
        </Button>
      </div>
    </dialog>
  );
}
