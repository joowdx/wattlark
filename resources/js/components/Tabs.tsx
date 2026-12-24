import { Link } from '@inertiajs/react';
import { cn } from '@/lib/utils';

export type Tab = {
    href: string;
    label: string;
    current?: boolean;
    /** Shown on the tab when above zero, with `countLabel` saying what it counts. */
    count?: number;
    countLabel?: string;
};

/** The pages of one section, as pills under the page's title. */
export default function Tabs({
    label,
    items,
}: {
    label: string;
    items: Tab[];
}) {
    return (
        <nav aria-label={label} className="flex flex-wrap gap-2 phone:gap-1.5">
            {items.map((tab) => {
                const { count = 0 } = tab;

                return (
                    <Link
                        key={tab.href}
                        href={tab.href}
                        aria-current={tab.current ? 'page' : undefined}
                        aria-label={
                            count > 0
                                ? `${tab.label}, ${tab.countLabel ?? count}`
                                : undefined
                        }
                        className={cn(
                            'inline-flex min-h-11 items-center gap-2 rounded-full bg-white/13 px-4 text-sm font-semibold transition-colors hover:bg-white/20',
                            tab.current &&
                                'bg-primary text-primary-foreground hover:bg-primary',
                        )}
                    >
                        {tab.label}
                        {count > 0 && (
                            <span
                                className={cn(
                                    'min-w-5.5 rounded-full bg-primary px-1.5 text-center font-bold text-primary-foreground',
                                    tab.current &&
                                        'bg-primary-foreground text-primary',
                                )}
                            >
                                {count}
                            </span>
                        )}
                    </Link>
                );
            })}
        </nav>
    );
}
