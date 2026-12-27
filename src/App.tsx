import { useEffect } from 'react';
import { Navigate, Route, Routes } from 'react-router';
import { AppShell } from '@/components/AppShell';
import { DashboardPage } from '@/pages/DashboardPage';
import { DevicesPage } from '@/pages/DevicesPage';
import { LcdPage } from '@/pages/LcdPage';
import { LightingPage } from '@/pages/LightingPage';
import { ProfilesPage } from '@/pages/ProfilesPage';
import { SettingsPage } from '@/pages/SettingsPage';
import { useDeviceStore } from '@/stores/deviceStore';

const REFRESH_INTERVAL_MS = 3000;

export function App() {
  const refresh = useDeviceStore((state) => state.refresh);

  // Picks up devices and OpenRGB starting or stopping. Each refresh waits for
  // the previous one.
  useEffect(() => {
    let timer: number | undefined;
    let stopped = false;
    async function poll() {
      await refresh();
      if (!stopped) timer = window.setTimeout(poll, REFRESH_INTERVAL_MS);
    }
    void poll();
    return () => {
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
        <Route path="lcd" element={<LcdPage />} />
        <Route path="profiles" element={<ProfilesPage />} />
        <Route path="settings" element={<SettingsPage />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Route>
    </Routes>
  );
}
