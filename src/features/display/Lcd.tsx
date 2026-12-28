import { t } from '@/i18n';
import type { DisplaySize, Profile, Readings } from '@/services/backend';
import { DisplayPreview } from './DisplayPreview';

/**
 * The display of the cooler. `live` keeps the readings on it up to date, and
 * `play` lets an animated picture move.
 */
export function Lcd({
  theme,
  display,
  readings = null,
  live = false,
  play = false,
  children,
}: {
  theme: Profile;
  display: DisplaySize;
  readings?: Readings | null;
  live?: boolean;
  play?: boolean;
  children?: React.ReactNode;
}) {
  const moves = play && theme.animated;
  return (
    <div
      className="lcd"
      style={{ aspectRatio: `${display.width} / ${display.height}` }}
    >
      {theme.picture && (
        <img
          src={theme.picture}
          alt={t('Display of {name}', { name: theme.name })}
          draggable={false}
        />
      )}
      {(live || moves) && theme.picture && (
        <DisplayPreview
          key={theme.id}
          profile={theme}
          display={display}
          readings={readings}
          play={moves}
        />
      )}
      {children}
    </div>
  );
}
