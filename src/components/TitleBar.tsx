import { cn } from 'cn';
import { useEffect, useState } from 'react';
import { t } from '@/i18n';
import {
  closeWindow,
  minimizeWindow,
  onMaximizeButton,
  onWindowState,
  openWindowMenu,
  toggleMaximizeWindow,
  type MaximizeButton,
} from '@/services/backend';
import icon from '../../src-tauri/icons/128x128.png';

/** Replaces the title bar of Windows. The empty part moves the window. */
export function TitleBar() {
  const [{ maximized, focused }, setState] = useState({
    maximized: false,
    focused: true,
  });
  // The mouse never reaches this button, see title_bar.rs.
  const [button, setButton] = useState<MaximizeButton>('none');

  useEffect(() => {
    const listening = [onWindowState(setState), onMaximizeButton(setButton)];
    for (const one of listening) one.catch(console.error);
    return () => {
      for (const one of listening) {
        one.then((stop) => stop()).catch(() => undefined);
      }
    };
  }, []);

  const run = (action: () => Promise<void>) => () =>
    void action().catch(console.error);

  return (
    <header className={cn('tbar', !focused && 'inactive')}>
      <div
        className="drag"
        data-tauri-drag-region
        onContextMenu={(event) => {
          event.preventDefault();
          run(openWindowMenu)();
        }}
      >
        <img src={icon} alt="" draggable={false} />
        <span className="truncate">Unified RGB Control</span>
      </div>
      <TitleButton label={t('Minimize')} onClick={run(minimizeWindow)}>
        <path d="M0 5.5h10" />
      </TitleButton>
      <TitleButton
        label={maximized ? t('Restore') : t('Maximize')}
        className={cn(
          button === 'hover' && 'is-hover',
          button === 'pressed' && 'is-press',
        )}
        onClick={run(toggleMaximizeWindow)}
      >
        <path
          d={maximized ? 'M.5 2.5h7v7h-7zM2.5 2.5v-2h7v7h-2' : 'M.5 .5h9v9h-9z'}
        />
      </TitleButton>
      <TitleButton
        label={t('Close to tray')}
        className="close"
        smooth
        onClick={run(closeWindow)}
      >
        <path d="M.5 .5l9 9M9.5 .5l-9 9" />
      </TitleButton>
    </header>
  );
}

function TitleButton({
  label,
  className,
  smooth = false,
  onClick,
  children,
}: {
  label: string;
  className?: string;
  /** For lines that are not straight. */
  smooth?: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      className={className}
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      <svg
        viewBox="0 0 10 10"
        shapeRendering={smooth ? undefined : 'crispEdges'}
        aria-hidden
      >
        {children}
      </svg>
    </button>
  );
}
