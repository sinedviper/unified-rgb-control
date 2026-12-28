import { Ellipsis, type LucideIcon } from 'lucide-react';
import { DropdownMenu as Radix } from 'radix-ui';
import { Button } from './button';

export interface MenuItem {
  icon: LucideIcon;
  label: string;
  onSelect: () => void;
}

/** Less common actions, behind three dots. */
export function Menu({
  label,
  items,
  disabled,
}: {
  label: string;
  items: MenuItem[];
  disabled?: boolean;
}) {
  return (
    <Radix.Root modal={false}>
      <Radix.Trigger asChild>
        <Button
          variant="ghost"
          size="icon"
          aria-label={label}
          title={label}
          disabled={disabled}
        >
          <Ellipsis />
        </Button>
      </Radix.Trigger>
      <Radix.Portal>
        <Radix.Content
          className="pop"
          align="end"
          sideOffset={6}
          collisionPadding={8}
        >
          {items.map(({ icon: Icon, label, onSelect }) => (
            <Radix.Item key={label} className="opt" onSelect={onSelect}>
              <Icon className="ic" aria-hidden />
              {label}
            </Radix.Item>
          ))}
        </Radix.Content>
      </Radix.Portal>
    </Radix.Root>
  );
}
