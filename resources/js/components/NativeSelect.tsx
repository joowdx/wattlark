import type { ComponentProps } from 'react';
import { cn } from '@/lib/utils';

/** A native select in the field style: the phone's own picker, 48px high. */
export default function NativeSelect({
    className,
    ...props
}: ComponentProps<'select'>) {
    return (
        <select
            {...props}
            className={cn(
                'min-h-12 w-full rounded-md border border-input bg-card px-3 text-base text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring aria-invalid:border-foreground aria-invalid:border-2',
                className,
            )}
        />
    );
}
