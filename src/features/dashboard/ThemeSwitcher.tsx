import { Check, Plus } from 'lucide-react';
import { t } from '@/i18n';
import { Lcd } from '@/features/display/Lcd';
import { themeRig } from '@/features/lamps/rig';
import { RigStrip } from '@/features/lamps/RigLamps';
import type { Profiles } from '@/services/backend';
import { useKnownDevices } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

/** One click applies a theme. */
export function ThemeSwitcher({
  data,
  shown,
  onNew,
}: {
  data: Profiles;
  /** The theme the page shows as chosen. */
  shown: number | null;
  onNew: () => void;
}) {
  const { apply, busy } = useProfileStore();
  const devices = useKnownDevices();
  return (
    <section aria-label={t('Switch theme')} className="switcher">
      {data.profiles.map((theme) => {
        const chosen = theme.id === shown;
        return (
          <button
            key={theme.id}
            type="button"
            className="tsw"
            aria-pressed={chosen}
            disabled={busy !== null}
            title={theme.name}
            onClick={() => {
              if (!chosen) void apply(theme.id);
            }}
          >
            <Lcd theme={theme} display={data.display} />
            <span className="flex min-w-0 flex-1 flex-col gap-1.5">
              <span className="flex items-center gap-1.5">
                <span className="lab min-w-0 flex-1 truncate">
                  {theme.name}
                </span>
                {chosen && <Check className="ic" aria-hidden />}
              </span>
              <RigStrip rig={themeRig(theme.lights, devices)} />
            </span>
          </button>
        );
      })}
      <button
        type="button"
        className="tsw new"
        disabled={busy !== null}
        onClick={onNew}
      >
        <Plus className="ic" aria-hidden />
        {t('New theme')}
      </button>
    </section>
  );
}
