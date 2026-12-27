import { useEffect } from 'react';
import { Navigate, Route, Routes } from 'react-router';
import { useWindowLook } from '@/components/useWindowLook';
import { AppShell } from '@/components/AppShell';
import { DashboardPage } from '@/pages/DashboardPage';
import { DevicesPage } from '@/pages/DevicesPage';
import { FansPage } from '@/pages/FansPage';
import { LcdPage } from '@/pages/LcdPage';
import { LightingPage } from '@/pages/LightingPage';
import { MousePage } from '@/pages/MousePage';
import { ProfilesPage } from '@/pages/ProfilesPage';
import { SettingsPage } from '@/pages/SettingsPage';
import { WallpapersPage } from '@/pages/WallpapersPage';
import { WindowsPage } from '@/pages/WindowsPage';
import { isWindowVisible } from '@/services/backend';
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

  return (
    <Routes>
      <Route element={<AppShell />}>
        <Route index element={<DashboardPage />} />
        <Route path="lighting" element={<LightingPage />} />
        <Route path="devices" element={<DevicesPage />} />
        <Route path="mouse" element={<MousePage />} />
        <Route path="fans" element={<FansPage />} />
        <Route path="lcd" element={<LcdPage />} />
        <Route path="windows" element={<WindowsPage />} />
        <Route path="wallpapers" element={<WallpapersPage />} />
        <Route path="profiles" element={<ProfilesPage />} />
        <Route path="settings" element={<SettingsPage />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Route>
    </Routes>
  );
}
