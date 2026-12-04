import { cva } from 'class-variance-authority';
import type { VariantProps } from 'class-variance-authority';
import { Slot } from 'radix-ui';
import * as React from 'react';
import { cn } from '@/lib/utils';

// Buttons per DESIGN.md "Buttons": quiet and outlined, one filled cobalt button per screen at
// most (none on Status), destructive only inside a confirm step. At least 44px tall.
const buttonVariants = cva(
    "inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 rounded-md text-[15px] whitespace-nowrap outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-5",
    {
        variants: {
            variant: {
                /** The one cobalt action on a screen. */
                default: 'bg-primary font-semibold text-primary-foreground',
                /** Ghost: the everyday action. */
                outline:
                    'border border-input bg-transparent text-foreground hover:bg-accent',
                /** Ghost, strong: the action that resolves something needing the owner. */
                strong: 'border border-rule bg-transparent text-foreground hover:bg-accent',
                /** Only inside a confirm step. */
                destructive:
                    'bg-destructive font-semibold text-destructive-foreground',
                link: 'h-auto min-h-11 px-0 text-foreground underline underline-offset-4 hover:text-primary',
            },
            size: {
                default: 'min-h-11 px-4',
                lg: 'min-h-12 px-5 text-base',
                icon: 'size-11',
            },
        },
        defaultVariants: {
            variant: 'outline',
            size: 'default',
        },
    },
);

function Button({
    className,
    variant = 'outline',
    size = 'default',
    asChild = false,
    ...props
}: React.ComponentProps<'button'> &
    VariantProps<typeof buttonVariants> & {
        asChild?: boolean;
    }) {
    const Comp = asChild ? Slot.Root : 'button';

    return (
        <Comp
            data-slot="button"
            data-variant={variant}
            data-size={size}
            className={cn(buttonVariants({ variant, size, className }))}
            {...props}
        />
    );
}

export { Button, buttonVariants };
