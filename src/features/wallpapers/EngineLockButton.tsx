import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { setEngineLockScreen } from '@/services/backend';
import type { Target } from './target';

/** The lock screen cannot move, so it gets a picture of the wallpaper. */
export function EngineLockButton({
  target: { id, busy, run },
  file,
  onDone,
}: {
  target: Target;
  file: string;
  onDone?: () => void;
}) {
  const [working, setWorking] = useState(false);
  return (
    <Button
      size="sm"
      variant="outline"
      disabled={busy || id === null}
      onClick={async () => {
        setWorking(true);
        await run(() => setEngineLockScreen(id!, file), 'Lock screen');
        setWorking(false);
        onDone?.();
      }}
    >
      {working ? 'Taking a picture…' : 'Lock screen'}
    </Button>
  );
}
