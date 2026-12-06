import { Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { counters, voidRequests } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

export type SalesPage = 'counter' | 'voids';

/** The owner's pages in the Sales section: the counter and the voids waiting for an answer (003 AS3-8). */
export default function SalesNav({ current }: { current: SalesPage }) {
    const { role, currentShop, pendingVoids } = usePage<SharedProps>().props;

    if (role !== 'owner' || !currentShop) {
        return null;
    }

    const pages = [
        {
            page: 'counter',
            label: 'Counter',
            href: counters.show.url(currentShop.id),
        },
        {
            page: 'voids',
            label: pendingVoids ? `Voids (${pendingVoids})` : 'Voids',
            href: voidRequests.index.url(currentShop.id),
        },
    ] as const;

    return (
        <nav aria-label="Sales" className="flex flex-wrap gap-1">
            {pages.map((p) => (
                <Button
                    key={p.page}
                    size="sm"
                    variant="ghost"
                    asChild
                    className={cn(p.page === current && 'bg-muted')}
                >
                    <Link
                        href={p.href}
                        aria-current={p.page === current ? 'page' : undefined}
                    >
                        {p.label}
                    </Link>
                </Button>
            ))}
        </nav>
    );
}
