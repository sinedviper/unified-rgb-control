import { Dialog as Radix } from 'radix-ui';
import type { ReactNode } from 'react';

/** Open while it is rendered. An element with `data-first` gets the focus. */
export function Dialog({
  title,
  children,
  footer,
  width,
  onClose,
}: {
  title: string;
  children?: ReactNode;
  footer: ReactNode;
  width?: number;
  onClose: () => void;
}) {
  return (
    <Radix.Root open onOpenChange={(open) => !open && onClose()}>
      <Radix.Portal>
        <Radix.Overlay className="scrim">
          <Radix.Content
            className="dlg"
            style={{ width }}
            aria-describedby={undefined}
            onOpenAutoFocus={(event) => {
              const first = (
                event.currentTarget as HTMLElement
              ).querySelector<HTMLElement>('[data-first]');
              if (!first) return;
              event.preventDefault();
              first.focus();
            }}
          >
            <Radix.Title className="h2">{title}</Radix.Title>
            {children}
            <footer>{footer}</footer>
          </Radix.Content>
        </Radix.Overlay>
      </Radix.Portal>
    </Radix.Root>
  );
}
