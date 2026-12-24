import { usePage } from '@inertiajs/react';
import Heading from '@/components/Heading';
import OfflineNotice from '@/components/OfflineNotice';
import SaleList from '@/components/SaleList';
import SalesNav from '@/components/SalesNav';
import AppLayout from '@/layouts/AppLayout';
import type { Money, Sale, SharedProps } from '@/types';

/**
 * The owner's sales of one of the shop's days made with no shift open (011 AS2-6), in the order rung
 * up, with each void and a way to ask for one.
 */
export default function NoShiftSales({
    date,
    sold_by,
    sales,
    cash,
    gcash,
    voided,
}: {
    date: string;
    /** Not `owner`: that is the shared prop of who is signed in. */
    sold_by: string;
    sales: Sale[];
    cash: Money;
    gcash: Money;
    voided: Money;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const amounts: [string, Money][] = [
        ['Cash', cash],
        ['GCash', gcash],
        ['Voided', voided],
    ];

    return (
        <AppLayout title="Sales with no shift" section="sales">
            <SalesNav current="shifts" />
            <Heading
                title="Sales with no shift"
                description={
                    sold_by
                        ? `${date}, sold by ${sold_by}. None of this money went into a shift's drawer.`
                        : date
                }
            />
            <OfflineNotice lastDay={date} />
            <dl className="grid grid-cols-3 gap-3 rounded-xl border bg-card p-4 shadow-xs">
                {amounts.map(([label, amount]) => (
                    <div key={label}>
                        <dt className="text-sm text-muted-foreground">
                            {label}
                        </dt>
                        <dd className="text-lg font-semibold tabular-nums">
                            {amount.text}
                        </dd>
                    </div>
                ))}
            </dl>
            <SaleList
                sales={sales}
                tz={tz}
                allVoids
                empty="No sales without a shift on this day."
            />
        </AppLayout>
    );
}
