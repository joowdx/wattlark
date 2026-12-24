import type { ComponentProps, ReactNode } from 'react';
import { PANEL } from '@/lib/look';
import { cn } from '@/lib/utils';

/**
 * One thing on a page with what can be done to it: its picture, its name, a few words, its
 * buttons. `below` is the form a button opens. Stands in a `<ul className="flex flex-col gap-3">`.
 */
export default function Row({
    picture,
    title,
    actions,
    below,
    children,
    className,
    ...item
}: Omit<ComponentProps<'li'>, 'title'> & {
    picture?: ReactNode;
    title: ReactNode;
    actions?: ReactNode;
    below?: ReactNode;
}) {
    return (
        <li className={cn(PANEL, 'flex flex-col gap-4', className)} {...item}>
            <div className="flex flex-wrap items-center gap-4">
                {picture}
                <div className="min-w-50 flex-1">
                    <p className="text-[1.0625rem] font-bold wrap-anywhere">
                        {title}
                    </p>
                    {children && (
                        <div className="text-sm text-muted-foreground">
                            {children}
                        </div>
                    )}
                </div>
                {actions && (
                    <div className="flex flex-wrap items-center gap-2">
                        {actions}
                    </div>
                )}
            </div>
            {below}
        </li>
    );
}
