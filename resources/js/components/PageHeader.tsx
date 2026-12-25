import type { ReactNode } from 'react';
import { cn } from '@/lib/utils';

/**
 * The top of a page: which section it is, its big title and the facts under it, on the wash of
 * colour that the frame draws (`tint` in the page's layout).
 */
export default function PageHeader({
    label,
    title,
    picture,
    children,
    className,
}: {
    label: string;
    title: string;
    picture?: ReactNode;
    children?: ReactNode;
    className?: string;
}) {
    return (
        <header
            data-part="header"
            className={cn(
                'flex items-end gap-6 pt-3 phone:flex-col phone:items-start phone:gap-4 phone:pt-1',
                className,
            )}
        >
            {picture && (
                <div className="w-50 shrink-0 self-start *:shadow-[0_16px_56px_rgba(0,0,0,.55)] phone:w-38 tablet:w-38">
                    {picture}
                </div>
            )}
            <div className="max-w-full min-w-0">
                <p className="text-sm font-semibold">{label}</p>
                <h1 className="mt-2 mb-3.5 -ml-0.5 text-[clamp(2.25rem,6vw,4.75rem)] leading-none font-bold tracking-[-.055em] wrap-anywhere phone:mb-2">
                    {title}
                </h1>
                {children && (
                    <div className="text-base text-[#e2e2e2]">{children}</div>
                )}
            </div>
        </header>
    );
}
