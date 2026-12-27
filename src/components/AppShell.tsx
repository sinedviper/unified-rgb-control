import {
  AppWindow,
  CircuitBoard,
  Fan,
  Images,
  LayoutDashboard,
  Monitor,
  Mouse,
  Palette,
  Settings,
  SwatchBook,
} from 'lucide-react';
import { cn } from 'cn';
import { NavLink, Outlet, useLocation } from 'react-router';
import { ErrorBoundary } from './ErrorBoundary';

const NAV_ITEMS = [
  { to: '/', label: 'Dashboard', icon: LayoutDashboard },
  { to: '/lighting', label: 'Lighting', icon: Palette },
  { to: '/devices', label: 'Devices', icon: CircuitBoard },
  { to: '/mouse', label: 'Mouse', icon: Mouse },
  { to: '/fans', label: 'Fans', icon: Fan },
  { to: '/lcd', label: 'LCD Display', icon: Monitor },
  { to: '/windows', label: 'Windows', icon: AppWindow },
  { to: '/wallpapers', label: 'Wallpapers', icon: Images },
  { to: '/profiles', label: 'Profiles', icon: SwatchBook },
  { to: '/settings', label: 'Settings', icon: Settings },
];

export function AppShell() {
  const { pathname } = useLocation();
  return (
    <div className="flex h-full">
      <aside className="flex w-56 shrink-0 flex-col border-r bg-sidebar px-3 py-5">
        <div className="mb-6 flex items-center gap-2.5 px-2">
          <img src="/icon.svg" alt="" className="size-7" />
          <span className="font-display text-sm font-semibold">
            Unified RGB Control
          </span>
        </div>
        <nav aria-label="Main" className="flex flex-col gap-1">
          {NAV_ITEMS.map(({ to, label, icon: Icon }) => (
            <NavLink
              key={to}
              to={to}
              end={to === '/'}
              className={({ isActive }) =>
                cn(
                  'flex items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring',
                  isActive
                    ? 'bg-accent font-medium text-foreground [&_svg]:text-primary'
                    : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground',
                )
              }
            >
              <Icon className="size-4" aria-hidden />
              {label}
            </NavLink>
          ))}
        </nav>
      </aside>
      <main className="min-w-0 flex-1 overflow-y-auto">
        <div className="mx-auto flex min-h-full max-w-5xl flex-col px-8 py-8">
          {/* The key lets another page work after an error. */}
          <ErrorBoundary key={pathname}>
            <Outlet />
          </ErrorBoundary>
        </div>
      </main>
    </div>
  );
}
