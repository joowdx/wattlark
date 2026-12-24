import { usePage } from '@inertiajs/react';
import Tabs from '@/components/Tabs';
import {
    counters,
    heldRecords as heldRoutes,
    itemSales,
    reconciliations,
    shifts,
    stock,
    voidRequests,
} from '@/lib/routes';
import type { SharedProps } from '@/types';

export type SalesPage =
    'shifts' | 'voids' | 'held' | 'items' | 'stock' | 'machines' | 'counter';

/**
 * The pages of Sales, with how many voids, held records and products wait for the owner. Held
 * records has a tab only once there was one (013 AS6-4).
 */
export default function SalesTabs({ current }: { current: SalesPage }) {
    const { currentShop, pendingVoids, stockAlerts, heldRecords } =
        usePage<SharedProps>().props;

    if (!currentShop) {
        return null;
    }

    const shop = currentShop.id;
    const held = heldRecords?.waiting ?? 0;
    const pages: {
        page: SalesPage;
        href: string;
        label: string;
        count?: number;
        countLabel?: string;
    }[] = [
        { page: 'shifts', label: 'Shifts', href: shifts.index.url(shop) },
        {
            page: 'voids',
            label: 'Voids',
            href: voidRequests.index.url(shop),
            count: pendingVoids ?? 0,
            countLabel: `${pendingVoids} waiting`,
        },
        ...(heldRecords?.ever
            ? [
                  {
                      page: 'held' as const,
                      label: 'Held records',
                      href: heldRoutes.index.url(shop),
                      count: held,
                      countLabel: `${held} waiting`,
                  },
              ]
            : []),
        {
            page: 'items',
            label: 'Item totals',
            href: itemSales.index.url(shop),
        },
        {
            page: 'stock',
            label: 'Stock',
            href: stock.index.url(shop),
            count: stockAlerts ?? 0,
            countLabel: `${stockAlerts} low or below zero`,
        },
        {
            page: 'machines',
            label: 'Machines',
            href: reconciliations.index.url(shop),
        },
        { page: 'counter', label: 'Counter', href: counters.show.url(shop) },
    ];

    return (
        <Tabs
            label="Sales"
            items={pages.map(({ page, ...tab }) => ({
                ...tab,
                current: page === current,
            }))}
        />
    );
}
