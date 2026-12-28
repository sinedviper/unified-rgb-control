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
import { ApplyMessage } from '@/features/profiles/ApplyMessage';
import { UnsavedLights } from '@/features/profiles/UnsavedLights';
import { Updates } from '@/features/updates/Updates';
import { ErrorBoundary } from './ErrorBoundary';
import { TitleBar } from './TitleBar';

const NAV_ITEMS = [
  { to: '/', label: 'Home', icon: House },
  { to: '/themes', label: 'Themes', icon: SwatchBook },
  { to: '/wallpapers', label: 'Wallpapers', icon: Images },
  { to: '/fans', label: 'Fans', icon: Fan },
  { to: '/devices', label: 'Devices', icon: Cable },
];

export function AppShell() {
  const { pathname } = useLocation();
  return (
    <div className="app">
      <TitleBar />
      <nav aria-label="Pages" className="rail">
        {NAV_ITEMS.map((item) => (
          <NavItem key={item.to} {...item} />
        ))}
        <span className="flex-1" />
        <NavItem to="/settings" label="Settings" icon={Settings} />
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
