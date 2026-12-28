import { Button } from '@/components/ui/button';

/** Puts a wallpaper on one of the screens of the theme. */
export function ScreenButton({
  screen,
  disabled,
  onClick,
}: {
  screen: 'Desktop' | 'Lock screen';
  disabled: boolean;
  onClick: () => void;
}) {
  return (
    <Button size="sm" variant="outline" disabled={disabled} onClick={onClick}>
      {screen}
    </Button>
  );
}

/** Shown while the lock screen gets a picture of a moving wallpaper. */
export const TAKING_PICTURE = 'Taking a picture…';
