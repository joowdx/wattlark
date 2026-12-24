import type { ReactNode } from 'react';
import { cn } from '@/lib/utils';

/** One number and its name; it goes in a `<dl>`. */
export default function StatTile({
    label,
    value,
    children,
    className,
}: {
    label: string;
    value: ReactNode;
    /** A small line under the number. */
    children?: ReactNode;
    className?: string;
}) {
    return (
        <div className={cn('rounded-lg bg-muted px-4 py-3.5', className)}>
            <dt className="text-sm text-muted-foreground">{label}</dt>
            <dd className="mt-0.5 text-[1.75rem] leading-tight font-bold tracking-[-.04em]">
                {value}
            </dd>
            {children}
        </div>
    );
}
