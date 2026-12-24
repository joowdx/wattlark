import { Link } from '@inertiajs/react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';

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
                    <Button
                        key={tab.href}
                        asChild
                        size="sm"
                        variant={tab.current ? 'default' : 'secondary'}
                    >
                        <Link
                            href={tab.href}
                            aria-current={tab.current ? 'page' : undefined}
                            aria-label={
                                count > 0
                                    ? `${tab.label}, ${tab.countLabel ?? count}`
                                    : undefined
                            }
                        >
                            {tab.label}
                            {count > 0 && (
                                <Badge
                                    variant={
                                        tab.current ? 'secondary' : 'default'
                                    }
                                    className="min-w-5.5 px-1.5 py-0"
                                >
                                    {count}
                                </Badge>
                            )}
                        </Link>
                    </Button>
                );
            })}
        </nav>
    );
}
