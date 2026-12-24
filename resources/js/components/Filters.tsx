import type { ComponentProps } from 'react';
import { cn } from '@/lib/utils';

/** The fields a list is narrowed by, in one line where there is room. */
export default function Filters({
    className,
    ...form
}: ComponentProps<'form'>) {
    return (
        <form
            className={cn(
                'grid grid-cols-2 items-end gap-3 min-[821px]:flex min-[821px]:flex-wrap',
                // A whole date does not fit half a small phone.
                'max-[479px]:*:col-span-2',
                className,
            )}
            {...form}
        />
    );
}
