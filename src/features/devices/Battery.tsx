import {
  BatteryCharging,
  BatteryFull,
  BatteryLow,
  BatteryMedium,
  Plug,
} from 'lucide-react';
import { cn } from 'cn';
import { t } from '@/i18n';
import type { DeviceBattery } from '@/services/backend';

const LOW = 15;

function iconOf({ level, charging, pluggedIn }: DeviceBattery) {
  if (charging) return BatteryCharging;
  if (pluggedIn || level === null) return Plug;
  if (level <= 30) return BatteryLow;
  return level <= 75 ? BatteryMedium : BatteryFull;
}

function stateOf({ level, charging, pluggedIn }: DeviceBattery) {
  if (charging) return t('Charging');
  if (pluggedIn) return level === 100 ? t('Charged') : t('On cable');
  return null;
}

/** The charge of a device, and whether it is on its cable. */
export function Battery({
  battery,
  className,
}: {
  battery: DeviceBattery | undefined;
  className?: string;
}) {
  if (!battery) return null;
  const Icon = iconOf(battery);
  const isLow =
    battery.level !== null && battery.level <= LOW && !battery.pluggedIn;
  const text = [
    battery.level !== null && `${battery.level}%`,
    stateOf(battery),
  ].filter(Boolean);
  return (
    <span
      className={cn('battery tn', isLow && 'low', className)}
      title={isLow ? t('Battery is low') : t('Battery')}
    >
      <Icon aria-hidden />
      <span className="sr-only">
        {isLow ? t('Battery is low') : t('Battery')}
      </span>
      <span className="truncate">{text.join(' · ')}</span>
    </span>
  );
}
