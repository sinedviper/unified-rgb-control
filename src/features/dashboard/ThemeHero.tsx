import {
  AppWindow,
  Check,
  Fan,
  Monitor,
  Palette,
  type LucideIcon,
} from 'lucide-react';
import { useState, type CSSProperties } from 'react';
import { Link } from 'react-router';
import { t, type Text } from '@/i18n';
import { Button } from '@/components/ui/button';
import { Lcd } from '@/features/display/Lcd';
import {
  currentRig,
  lampStatesOf,
  mainColor,
  themeRig,
} from '@/features/lamps/rig';
import { useBatteries } from '@/features/devices/useBatteries';
import { useFans } from '@/features/fans/useFans';
import { DeviceLine } from '@/features/lamps/RigLamps';
import { toHex } from '@/features/lighting/color';
import type { DisplaySize, Profile, Readings } from '@/services/backend';
import { useDeviceStore, useKnownDevices } from '@/stores/deviceStore';

const PARTS: { tab: string; label: Text; icon: LucideIcon }[] = [
  { tab: 'lighting', label: 'Lighting', icon: Palette },
  { tab: 'display', label: 'Display', icon: Monitor },
  { tab: 'windows', label: 'Windows', icon: AppWindow },
  { tab: 'fans', label: 'Fans', icon: Fan },
];

/** The theme that is on, and what the devices show. */
export function ThemeHero({
  theme,
  display,
  readings,
  applying,
}: {
  theme: Profile;
  display: DisplaySize;
  readings: Readings | null;
  applying: boolean;
}) {
  const lampStates = useDeviceStore((state) => state.lampStates);
  const devices = useKnownDevices();
  const batteries = useBatteries();
  const hasFans = useFans();
  const [over, setOver] = useState(false);

  const wanted = themeRig(theme.lights, devices);
  const rig =
    applying || !devices
      ? wanted
      : [...currentRig(devices), ...wanted.filter(({ missing }) => missing)];
  const wash = theme.accent ?? mainColor(theme.lights);

  return (
    <section
      className="card hero"
      style={{ '--wash': wash ? toHex(wash) : 'transparent' } as CSSProperties}
    >
      <div
        className="screen"
        onPointerEnter={() => setOver(true)}
        onPointerLeave={() => setOver(false)}
      >
        <Lcd
          theme={theme}
          display={display}
          readings={readings}
          live
          play={over}
        >
          {!theme.picture && (
            <Link
              to={`/themes/${theme.id}/display`}
              className="absolute inset-0 grid place-content-center justify-items-center gap-2 text-muted-foreground hover:text-foreground"
            >
              <Monitor className="size-6" strokeWidth={1.5} aria-hidden />
              {t('Design the display')}
            </Link>
          )}
        </Lcd>
      </div>
      <div className="flex min-w-0 flex-col justify-between">
        <div className="mb-1.5 flex items-center gap-3.5">
          <h1 className="big truncate" title={theme.name}>
            {theme.name}
          </h1>
          <span className="tag">
            {applying ? (
              t('Applying')
            ) : (
              <>
                <Check aria-hidden />
                {t('Active')}
              </>
            )}
          </span>
        </div>
        {rig.length > 0 ? (
          <ul>
            {rig.map((device) => (
              <DeviceLine
                key={device.key}
                device={device}
                battery={batteries.find(
                  (b) => b.integrationId === device.integrationId,
                )}
                states={devices ? lampStates : lampStatesOf(wanted)}
              />
            ))}
          </ul>
        ) : (
          <p className="muted my-4">
            {t('No lights found.')}{' '}
            <Link to="/devices" className="text-foreground underline">
              {t('Check the connections')}
            </Link>
          </p>
        )}
        <div className="mt-3 flex flex-wrap gap-2">
          {PARTS.filter(({ tab }) => hasFans || tab !== 'fans').map(
            ({ tab, label, icon: Icon }) => (
              <Button key={tab} asChild variant="outline">
                <Link to={`/themes/${theme.id}/${tab}`} draggable={false}>
                  <Icon />
                  {t(label)}
                </Link>
              </Button>
            ),
          )}
        </div>
      </div>
    </section>
  );
}
