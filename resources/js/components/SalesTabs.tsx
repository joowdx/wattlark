import { usePage } from '@inertiajs/react';
import Tabs from '@/components/Tabs';
import {
    counters,
    heldRecords as heldRoutes,
    itemSales,
    paymentsTaken,
    reconciliations,
    shifts,
    stock,
    voidRequests,
} from '@/lib/routes';
import { SALES } from '@/lib/sales';
import type { SalesPage } from '@/lib/sales';
import type { SharedProps } from '@/types';

/**
 * The pages of Sales, with how many voids, held records and products wait for the owner. Held
 * records has a tab only once there was one (013 AS6-4).
 */
export default function SalesTabs({ current }: { current: SalesPage }) {
    const {
        currentShop,
        paymentsToCheck,
        pendingVoids,
        stockAlerts,
        heldRecords,
    } = usePage<SharedProps>().props;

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
        {
            page: 'shifts',
            label: SALES.shifts.name,
            href: shifts.index.url(shop),
        },
        {
            page: 'payments',
            label: SALES.payments.name,
            href: paymentsTaken.index.url(shop),
            count: paymentsToCheck ?? 0,
            countLabel: `${paymentsToCheck} ${paymentsToCheck === 1 ? 'needs' : 'need'} a look`,
        },
        {
            page: 'voids',
            label: SALES.voids.name,
            href: voidRequests.index.url(shop),
            count: pendingVoids ?? 0,
            countLabel: `${pendingVoids} waiting`,
        },
        ...(heldRecords?.ever
            ? [
                  {
                      page: 'held' as const,
                      label: SALES.held.name,
                      href: heldRoutes.index.url(shop),
                      count: held,
                      countLabel: `${held} waiting`,
                  },
              ]
            : []),
        {
            page: 'items',
            label: SALES.items.name,
            href: itemSales.index.url(shop),
        },
        {
            page: 'stock',
            label: SALES.stock.name,
            href: stock.index.url(shop),
            count: stockAlerts ?? 0,
            countLabel: `${stockAlerts} low or below zero`,
        },
        {
            page: 'machines',
            label: SALES.machines.name,
            href: reconciliations.index.url(shop),
        },
        {
            page: 'counter',
            label: SALES.counter.name,
            href: counters.show.url(shop),
        },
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
