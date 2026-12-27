import { useState } from 'react';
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
  const [text, setText] = useState(String(zone.ledCount ?? 0));
  const [error, setError] = useState<string | null>(null);

  async function finish() {
    const count = Math.min(Number(text), max);
    setText(String(count));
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
      {error && (
        <span role="alert" className="text-destructive">
          {error}
        </span>
      )}
      <input
        inputMode="numeric"
        aria-label={`Number of LEDs on ${zone.name}`}
        title={`Up to ${max}. 0 if nothing is connected.`}
        value={text}
        onChange={(event) => setText(event.target.value.replace(/\D/g, ''))}
        onBlur={() => void finish()}
        onKeyDown={(event) => {
          if (event.key === 'Enter') event.currentTarget.blur();
        }}
        className="h-7 w-14 rounded border bg-background px-2 text-right tabular-nums outline-none focus-visible:border-ring"
      />
      LEDs
    </>
  );
}
