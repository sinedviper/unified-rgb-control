import { Palette } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';
import { SaveToTheme } from '@/features/profiles/SaveToTheme';
import { useDeviceStore } from '@/stores/deviceStore';
import { LightingControls } from './LightingControls';

export function Lighting() {
  const devices = useDeviceStore((state) => state.devices).filter(
    (device) => device.supportsColor,
  );
  if (devices.length === 0) {
    return (
      <EmptyState icon={Palette} title="Nothing to control">
        Colors can be set here once a supported device is connected.
      </EmptyState>
    );
  }
  return (
    <>
      <SaveToTheme />
      <LightingControls devices={devices} />
    </>
  );
}
