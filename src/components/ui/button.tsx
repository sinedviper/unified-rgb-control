import * as React from 'react';
import { cva, type VariantProps } from 'class-variance-authority';
import { cn } from 'cn';
import { Trash2 } from 'lucide-react';
import { Slot } from 'radix-ui';

const buttonVariants = cva('btn', {
  variants: {
    variant: {
      /** One per view at most. */
      default: 'primary',
      outline: '',
      secondary: '',
      ghost: 'ghost',
      /** Only to confirm a deletion. */
      destructive: 'danger',
    },
    size: {
      default: '',
      sm: 'sm',
      icon: 'icon',
      'icon-sm': 'icon sm',
      'icon-xs': 'icon xs',
    },
  },
  defaultVariants: { variant: 'default', size: 'default' },
});

export function Button({
  className,
  variant,
  size,
  asChild = false,
  children,
  ...props
}: React.ComponentProps<'button'> &
  VariantProps<typeof buttonVariants> & { asChild?: boolean }) {
  const classes = cn(buttonVariants({ variant, size }), className);
  if (asChild) {
    return (
      <Slot.Root className={classes} {...props}>
        {children}
      </Slot.Root>
    );
  }
  return (
    <button type="button" className={classes} {...props}>
      {variant === 'destructive' && (
        <span className="hz" aria-hidden>
          <Trash2 />
        </span>
      )}
      {children}
    </button>
  );
}
