import {
  Cable,
  Fan,
  House,
  Images,
  Settings,
  SwatchBook,
  type LucideIcon,
} from 'lucide-react';
import { NavLink, Outlet, useLocation } from 'react-router';
import { t } from '@/i18n';
import { useFans } from '@/features/fans/useFans';
import { ApplyMessage } from '@/features/profiles/ApplyMessage';
import { UnsavedLights } from '@/features/profiles/UnsavedLights';
import { Updates } from '@/features/updates/Updates';
import { ErrorBoundary } from './ErrorBoundary';
import { TitleBar } from './TitleBar';

const NAV_ITEMS = [
  { to: '/', label: 'Home' as const, icon: House },
  { to: '/themes', label: 'Themes' as const, icon: SwatchBook },
  { to: '/wallpapers', label: 'Wallpapers' as const, icon: Images },
  { to: '/fans', label: 'Fans' as const, icon: Fan },
  { to: '/devices', label: 'Devices' as const, icon: Cable },
];

export function AppShell() {
  const { pathname } = useLocation();
  const hasFans = useFans();
  return (
    <div className="app">
      <TitleBar />
      <nav aria-label={t('Pages')} className="rail">
        {NAV_ITEMS.filter(({ to }) => hasFans || to !== '/fans').map(
          ({ label, ...item }) => (
            <NavItem key={item.to} label={t(label)} {...item} />
          ),
        )}
        <span className="flex-1" />
        <NavItem to="/settings" label={t('Settings')} icon={Settings} />
      </nav>
      <main className="main">
        {/* The key lets another page work after an error. */}
        <ErrorBoundary key={pathname}>
          <Outlet />
        </ErrorBoundary>
        <ApplyMessage />
        <UnsavedLights />
        <Updates />
      </main>
    </div>
  );
}

function NavItem({
  to,
  label,
  icon: Icon,
}: {
  to: string;
  label: string;
  icon: LucideIcon;
}) {
  return (
    <NavLink to={to} end={to === '/'} draggable={false}>
      <Icon className="ic" aria-hidden />
      {label}
    </NavLink>
  );
}
