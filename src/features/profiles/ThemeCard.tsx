import { cn } from 'cn';
import {
  Check,
  Monitor,
  Pencil,
  Play,
  RefreshCw,
  Trash2,
  Type,
} from 'lucide-react';
import { useState } from 'react';
import { Link } from 'react-router';
import { t } from '@/i18n';
import { useFans } from '@/features/fans/useFans';
import { Button } from '@/components/ui/button';
import { Menu } from '@/components/ui/menu';
import { Lcd } from '@/features/display/Lcd';
import { describeLight, themeRig } from '@/features/lamps/rig';
import { RigStrip } from '@/features/lamps/RigLamps';
import type { DisplaySize, Profile, ThemeLight } from '@/services/backend';
import { useKnownDevices } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';
import { DeleteTheme, RenameTheme, ReplaceLights } from './ThemeDialogs';

function effectsOf(lights: ThemeLight[]) {
  const names = lights.map(({ lighting }) =>
    lighting.type === 'static' ? t('Static') : describeLight(lighting),
  );
  return [...new Set(names)].join(', ');
}

export function ThemeCard({
  theme,
  active,
  display,
  fans,
}: {
  theme: Profile;
  active: boolean;
  display: DisplaySize;
  /** Name of the fan profile it turns on, if it is known. */
  fans: string | null;
}) {
  const { apply, busy, applying } = useProfileStore();
  const devices = useKnownDevices();
  const hasFans = useFans();
  const [over, setOver] = useState(false);
  const [dialog, setDialog] = useState<'rename' | 'replace' | 'delete' | null>(
    null,
  );
  const { id, name } = theme;
  const close = () => setDialog(null);
  const edit = (
    <Button asChild variant="outline" className={cn(active && 'flex-1')}>
      <Link to={`/themes/${id}/lighting`} draggable={false}>
        <Pencil />
        {t('Edit')}
      </Link>
    </Button>
  );

  return (
    <li
      className={cn('card tcard', active && 'active')}
      onPointerEnter={() => setOver(true)}
      onPointerLeave={() => setOver(false)}
    >
      <Lcd theme={theme} display={display} play={over}>
        {!theme.picture && (
          <Link
            to={`/themes/${id}/display`}
            className="absolute inset-0 grid place-content-center justify-items-center gap-2 text-muted-foreground hover:text-foreground"
          >
            <Monitor className="size-6" strokeWidth={1.5} aria-hidden />
            {t('Design the display')}
          </Link>
        )}
        {theme.animated && (
          <span className="tag over absolute top-2.5 right-2.5">
            <Play aria-hidden />
            {t('Animated')}
          </span>
        )}
      </Lcd>
      <RigStrip rig={themeRig(theme.lights, devices)} play={over} />
      <div className="bd">
        <div className="flex items-center gap-2">
          <h2 className="h2 min-w-0 flex-1 truncate" title={name}>
            {name}
          </h2>
          {active && (
            <span className="tag on">
              <Check aria-hidden />
              {t('Active')}
            </span>
          )}
        </div>
        <p className="small muted">
          {effectsOf(theme.lights)}.{' '}
          {hasFans &&
            (theme.fans === null
              ? t('Fans stay as they are.')
              : fans && t('Fans: {fans}.', { fans }))}
        </p>
        <div className="mt-auto flex items-center gap-2">
          {!active && (
            <Button
              className="flex-1"
              disabled={busy !== null}
              onClick={() => void apply(id)}
            >
              {applying?.id === id ? t('Applying') : t('Apply')}
            </Button>
          )}
          {edit}
          <Menu
            label={t('More for {name}', { name })}
            disabled={busy !== null}
            items={[
              {
                icon: Type,
                label: t('Rename'),
                onSelect: () => setDialog('rename'),
              },
              {
                icon: RefreshCw,
                label: t('Replace colors with current lighting'),
                onSelect: () => setDialog('replace'),
              },
              {
                icon: Trash2,
                label: t('Delete…'),
                onSelect: () => setDialog('delete'),
              },
            ]}
          />
        </div>
      </div>
      {dialog === 'rename' && <RenameTheme theme={theme} onClose={close} />}
      {dialog === 'replace' && <ReplaceLights theme={theme} onClose={close} />}
      {dialog === 'delete' && (
        <DeleteTheme theme={theme} display={display} onClose={close} />
      )}
    </li>
  );
}
