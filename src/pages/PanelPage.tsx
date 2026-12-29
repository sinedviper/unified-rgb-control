import { Check, LoaderCircle } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { t } from '@/i18n';
import { ThemesError } from '@/components/LoadError';
import { Button } from '@/components/ui/button';
import { Message } from '@/components/ui/message';
import { Battery } from '@/features/devices/Battery';
import { useBatteries } from '@/features/devices/useBatteries';
import { Lcd } from '@/features/display/Lcd';
import { themeRig } from '@/features/lamps/rig';
import { RigStrip } from '@/features/lamps/RigLamps';
import { useReadings } from '@/features/system/useReadings';
import { UpdateMessage } from '@/features/updates/UpdateMessage';
import { useUpdate } from '@/features/updates/useUpdate';
import {
  askForTheme,
  fitPanel,
  hidePanel,
  onPanelOpened,
  onThemeApplied,
  quitApp,
  showMainWindow,
} from '@/services/backend';
import { useDeviceStore, useKnownDevices } from '@/stores/deviceStore';
import { useProfileStore } from '@/stores/profileStore';

/** Opens above the clock. The main window does the work, also when hidden. */
export function PanelPage() {
  const { data, load } = useProfileStore();
  const refresh = useDeviceStore((state) => state.refresh);
  const devices = useKnownDevices();
  const [opened, setOpened] = useState(0);
  const readings = useReadings(opened);
  const { view, news } = useUpdate();
  const batteries = useBatteries();
  const [applying, setApplying] = useState<number | null>(null);
  const [isIncomplete, setIsIncomplete] = useState(false);
  const box = useRef<HTMLDivElement>(null);

  const reload = useCallback(async () => {
    await Promise.all([load(), refresh()]);
  }, [load, refresh]);

  useEffect(() => {
    void reload();
    const listening = [
      onPanelOpened(() => {
        setOpened((count) => count + 1);
        setIsIncomplete(false);
        void reload();
      }),
      onThemeApplied((worked) => {
        setApplying(null);
        setIsIncomplete(!worked);
        void reload();
      }),
    ];
    for (const one of listening) one.catch(console.error);
    return () => {
      for (const one of listening) {
        one.then((stop) => stop()).catch(() => undefined);
      }
    };
  }, [reload]);

  // It becomes visible with the first size.
  const isReady = data !== null && view !== null;
  useEffect(() => {
    if (!isReady) return;
    const observer = new ResizeObserver(() => {
      fitPanel(box.current!.offsetHeight).catch(console.error);
    });
    observer.observe(box.current!);
    return () => observer.disconnect();
  }, [isReady]);

  const readingsText = [
    ['CPU', readings?.cpuTemperature, '°C'],
    ['GPU', readings?.gpuTemperature, '°C'],
    // Not every motherboard has a pump. That is known with the temperature.
    ...(readings?.cpuTemperature != null && readings.pump == null
      ? []
      : [[t('Pump'), readings?.pump, 'rpm'] as const]),
  ] as const;

  return (
    <div
      ref={box}
      className="tray"
      onKeyDown={(event) => {
        if (event.key === 'Escape') void hidePanel();
      }}
    >
      <main className="tray-card">
        <h1 className="sr-only">{t('Quick panel')}</h1>
        {view && <UpdateMessage view={view} news={news} />}
        <ThemesError />
        {data?.profiles.length === 0 && (
          <p className="muted small px-1.5 py-2">
            {t('No theme yet. Open the app to create one.')}
          </p>
        )}
        <div className="flex max-h-90 flex-col gap-2 overflow-auto p-0.5">
          {data?.profiles.map((theme) => {
            const chosen = theme.id === (applying ?? data.active);
            return (
              <button
                key={theme.id}
                type="button"
                className="tsw flex-none"
                aria-pressed={chosen}
                disabled={applying !== null}
                onClick={() => {
                  if (chosen) return;
                  setIsIncomplete(false);
                  setApplying(theme.id);
                  askForTheme(theme.id).catch(() => setApplying(null));
                }}
              >
                <Lcd theme={theme} display={data.display} />
                <span className="flex min-w-0 flex-1 flex-col gap-1.5">
                  <span className="flex items-center gap-1.5">
                    <span className="lab min-w-0 flex-1 truncate">
                      {theme.name}
                    </span>
                    {theme.id === applying ? (
                      <LoaderCircle
                        className="ic spin"
                        aria-label={t('Applying')}
                      />
                    ) : (
                      chosen && <Check className="ic" aria-hidden />
                    )}
                  </span>
                  <RigStrip rig={themeRig(theme.lights, devices)} />
                </span>
              </button>
            );
          })}
        </div>
        {isIncomplete && (
          <Message kind="warn" title={t('Not everything worked')}>
            {t('Open the app to see why.')}
          </Message>
        )}
        <dl className="small tn flex justify-between px-1.5">
          {readingsText.map(([name, value, unit]) => (
            <div key={name} className="flex gap-1.5">
              <dt className="muted">{name}</dt>
              <dd>
                {value == null
                  ? '–'
                  : unit === 'rpm'
                    ? t('{speed} rpm', { speed: value })
                    : `${value} ${unit}`}
              </dd>
            </div>
          ))}
        </dl>
        {batteries.length > 0 && (
          <dl className="small tn flex flex-wrap justify-between gap-x-3 px-1.5">
            {batteries.map((battery) => (
              <div
                key={battery.integrationId}
                className="flex items-center gap-1.5"
              >
                <dt className="muted">
                  {battery.integrationId === 'logitech'
                    ? t('Mouse')
                    : t('Keyboard')}
                </dt>
                <dd>
                  <Battery battery={battery} />
                </dd>
              </div>
            ))}
          </dl>
        )}
        <div className="flex gap-2">
          <Button
            size="sm"
            variant="outline"
            className="flex-1"
            onClick={() => {
              void showMainWindow();
              void hidePanel();
            }}
          >
            {t('Open')}
          </Button>
          <Button size="sm" variant="ghost" onClick={() => void quitApp()}>
            {t('Quit')}
          </Button>
        </div>
      </main>
    </div>
  );
}
