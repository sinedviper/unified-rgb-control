import { Palette } from 'lucide-react';
import { EmptyState } from '@/components/EmptyState';
import { PageHeader } from '@/components/PageHeader';
import { LightingControls } from '@/features/lighting/LightingControls';
import { SaveToProfile } from '@/features/profiles/SaveToProfile';
import { useDeviceStore } from '@/stores/deviceStore';

export function LightingPage() {
  const devices = useDeviceStore((state) => state.devices).filter(
    (device) => device.supportsColor,
  );

  return (
    <>
      <PageHeader
        title="Lighting"
        description="Changes are applied as you make them."
      />
      {devices.length > 0 ? (
        <>
          <SaveToProfile />
          <LightingControls devices={devices} />
        </>
      ) : (
        <EmptyState icon={Palette} title="Nothing to control">
          <p>Colors can be set here once a supported device is connected.</p>
        </EmptyState>
      )}
    </>
  );
}
