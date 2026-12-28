import { useEffect } from 'react';
import { Navigate, Route, Routes } from 'react-router';
import { useWindowLook } from '@/components/useWindowLook';
import { AppShell } from '@/components/AppShell';
import { DevicesPage } from '@/pages/DevicesPage';
import { FansPage } from '@/pages/FansPage';
import { HomePage } from '@/pages/HomePage';
import { LightingPage } from '@/pages/LightingPage';
import { MousePage } from '@/pages/MousePage';
import { SettingsPage } from '@/pages/SettingsPage';
import { ThemePage } from '@/pages/ThemePage';
import { ThemesPage } from '@/pages/ThemesPage';
import { WallpapersPage } from '@/pages/WallpapersPage';
import { isWindowVisible, onLightAnswer } from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';

const REFRESH_INTERVAL_MS = 3000;

export function App() {
  useWindowLook();
  const refresh = useDeviceStore((state) => state.refresh);

  // Picks up devices and OpenRGB starting or stopping. Each refresh waits for
  // the previous one. Nothing is read while the window is hidden in the tray.
  useEffect(() => {
    let timer: number | undefined;
    let stopped = false;
    async function poll() {
      if (await isWindowVisible()) await refresh();
      if (!stopped) timer = window.setTimeout(poll, REFRESH_INTERVAL_MS);
    }
    void poll();
    const refreshNow = () => void refresh();
    window.addEventListener('focus', refreshNow);
    return () => {
      window.removeEventListener('focus', refreshNow);
      stopped = true;
      window.clearTimeout(timer);
    };
  }, [refresh]);

  useEffect(() => {
    const { answer } = useDeviceStore.getState();
    const listening = onLightAnswer(answer);
    listening.catch((reason: unknown) => console.error(reason));
    return () => void listening.then((stop) => stop()).catch(() => {});
  }, []);

  return (
    <Routes>
      <Route element={<AppShell />}>
        <Route index element={<HomePage />} />
        <Route path="themes" element={<ThemesPage />} />
        <Route path="themes/:id/:tab?" element={<ThemePage />} />
        <Route path="themes/lights" element={<LightingPage />} />
        <Route path="wallpapers" element={<WallpapersPage />} />
        <Route path="fans" element={<FansPage />} />
        <Route path="devices" element={<DevicesPage />} />
        <Route path="devices/mouse" element={<MousePage />} />
        <Route path="settings" element={<SettingsPage />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Route>
    </Routes>
  );
}
