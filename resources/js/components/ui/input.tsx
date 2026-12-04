import * as React from 'react';
import { cn } from '@/lib/utils';

// Fields per DESIGN.md "Inputs / Fields": 48px tall, 16px text so phones do not zoom, cobalt
// focus outline, and an invalid field gets a 2px ink border (never red).
function Input({ className, type, ...props }: React.ComponentProps<'input'>) {
    return (
        <input
            type={type}
            data-slot="input"
            className={cn(
                'h-12 w-full min-w-0 rounded-md border border-input bg-popover px-3 text-base text-foreground caret-primary outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50',
                'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring',
                'aria-invalid:border-2 aria-invalid:border-rule',
                className,
            )}
            {...props}
        />
    );
}

export { Input };
