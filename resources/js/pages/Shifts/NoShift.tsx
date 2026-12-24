import { usePage } from '@inertiajs/react';
import OfflineNotice from '@/components/OfflineNotice';
import PageHeader from '@/components/PageHeader';
import SaleList from '@/components/SaleList';
import SalesTabs from '@/components/SalesTabs';
import StatTile from '@/components/StatTile';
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
        <>
            <PageHeader label="Sales" title="Sales with no shift">
                {sold_by
                    ? `${date}, sold by ${sold_by}. None of this money went into a shift's drawer.`
                    : date}
            </PageHeader>
            <SalesTabs current="shifts" />
            <OfflineNotice lastDay={date} />
            <dl className="grid grid-cols-3 gap-3 phone:grid-cols-1">
                {amounts.map(([label, amount]) => (
                    <StatTile key={label} label={label} value={amount.text} />
                ))}
            </dl>
            <SaleList
                sales={sales}
                tz={tz}
                allVoids
                empty="No sales without a shift on this day."
            />
        </>
    );
}

NoShiftSales.layout = {
    title: 'Sales with no shift',
    section: 'sales',
    tint: '#4B2A86',
};
