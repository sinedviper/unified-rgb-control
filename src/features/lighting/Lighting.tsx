import { Palette } from 'lucide-react';
import { useState } from 'react';
import { t } from '@/i18n';
import { EmptyState } from '@/components/EmptyState';
import { SaveToTheme } from '@/features/profiles/SaveToTheme';
import { useDeviceStore } from '@/stores/deviceStore';
import { LightSettings } from './LightSettings';
import { LightTargets } from './LightTargets';
import { buildOptions } from './targets';

export function Lighting() {
  const { devices, lampStates, lightsVersion } = useDeviceStore();
  const [selectedKey, setSelectedKey] = useState('all');
  const options = buildOptions(devices);
  if (options.length === 1) {
    return (
      <EmptyState icon={Palette} title={t('Nothing to control')}>
        {t('Colors can be set here once a supported device is connected.')}
      </EmptyState>
    );
  }
  // Falls back to every device if the selected one has disappeared.
  const selected = options.find((o) => o.key === selectedKey) ?? options[0];
  return (
    <>
      <div className="light">
        <LightTargets
          options={options}
          selected={selected.key}
          states={lampStates}
          onSelect={setSelectedKey}
        />
        <LightSettings
          key={`${selected.key} ${lightsVersion}`}
          option={selected}
        />
      </div>
      <SaveToTheme />
    </>
  );
}
