import { Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import {
    counters,
    heldRecords as heldRoutes,
    itemSales,
    reconciliations,
    shifts,
    stock,
    voidRequests,
} from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

export type SalesPage =
    'counter' | 'voids' | 'held' | 'shifts' | 'items' | 'stock' | 'machines';

/** The owner's pages in the Sales section: the counter, the voids waiting for an answer, the shifts, the item totals, the product stock and the machines' counts (003 AS3-8, US4; 004 US3; 010 US3-5), and once there was one, the records held for the owner's word (013 AS6-4). */
export default function SalesNav({ current }: { current: SalesPage }) {
    const { role, currentShop, pendingVoids, stockAlerts, heldRecords } =
        usePage<SharedProps>().props;

    if (role !== 'owner' || !currentShop) {
        return null;
    }

    const held = heldRecords?.waiting ?? 0;
    const pages: {
        page: SalesPage;
        label: string;
        spoken?: string;
        href: string;
    }[] = [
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
        ...(heldRecords?.ever
            ? [
                  {
                      page: 'held' as const,
                      label: held ? `Held records (${held})` : 'Held records',
                      spoken: held
                          ? `${held} held ${held === 1 ? 'record' : 'records'}`
                          : undefined,
                      href: heldRoutes.index.url(currentShop.id),
                  },
              ]
            : []),
        {
            page: 'shifts',
            label: 'Shifts',
            href: shifts.index.url(currentShop.id),
        },
        {
            page: 'items',
            label: 'Item totals',
            href: itemSales.index.url(currentShop.id),
        },
        {
            page: 'stock',
            label: stockAlerts ? `Stock (${stockAlerts})` : 'Stock',
            href: stock.index.url(currentShop.id),
        },
        {
            page: 'machines',
            label: 'Machines',
            href: reconciliations.index.url(currentShop.id),
        },
    ];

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
                        aria-label={p.spoken}
                        aria-current={p.page === current ? 'page' : undefined}
                    >
                        {p.label}
                    </Link>
                </Button>
            ))}
        </nav>
    );
}
