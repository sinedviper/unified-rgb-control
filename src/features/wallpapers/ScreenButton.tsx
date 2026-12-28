import { t, type Text } from '@/i18n';
import type { WindowsScreen } from '@/services/backend';
import { Button } from '@/components/ui/button';

export const SCREENS: Record<WindowsScreen, Text> = {
  desktop: 'Desktop',
  lock: 'Lock screen',
};

/** Puts a wallpaper on one of the screens of the theme. */
export function ScreenButton({
  screen,
  disabled,
  onClick,
}: {
  screen: WindowsScreen;
  disabled: boolean;
  onClick: () => void;
}) {
  return (
    <Button size="sm" variant="outline" disabled={disabled} onClick={onClick}>
      {t(SCREENS[screen])}
    </Button>
  );
}

/** Shown while the lock screen gets a picture of a moving wallpaper. */
export const TAKING_PICTURE: Text = 'Taking a picture…';
