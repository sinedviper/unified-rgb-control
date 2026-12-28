import { useState } from 'react';
import { errorText, t } from '@/i18n';
import { NumberField } from '@/components/ui/field';
import { setLedCount, type Device, type DeviceZone } from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';

/** For headers, which cannot tell how many LEDs are connected. */
export function LedCountInput({
  device,
  zone,
  max,
}: {
  device: Device;
  zone: DeviceZone;
  max: number;
}) {
  const refresh = useDeviceStore((state) => state.refresh);
  const [error, setError] = useState<string | null>(null);

  async function change(entered: number) {
    const count = Math.min(entered, max);
    if (count === zone.ledCount) return;
    try {
      await setLedCount(device, zone.index, count);
      setError(null);
    } catch (reason) {
      setError(String(reason));
    }
    await refresh();
  }

  return (
    <>
      {error && <span role="alert">{errorText(error)}</span>}
      <NumberField
        key={zone.ledCount}
        label={t('Number of LEDs on {name}', { name: zone.name })}
        title={t('Up to {max}. 0 if nothing is connected.', { max })}
        value={zone.ledCount ?? 0}
        onChange={(count) => void change(count)}
      />
      {t('LEDs')}
    </>
  );
}
