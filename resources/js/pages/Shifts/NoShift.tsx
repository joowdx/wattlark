import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import Heading from '@/components/Heading';
import { MethodFigure } from '@/components/MethodTotals';
import OfflineNotice from '@/components/OfflineNotice';
import SaleList from '@/components/SaleList';
import SalesNav from '@/components/SalesNav';
import type { MethodTotal, Money, Sale, SharedProps } from '@/types';

/**
 * The owner's sales of one of the shop's days made with no shift open (011 AS2-6), in the order rung
 * up, with each void and a way to ask for one.
 */
export default function NoShiftSales({
    date,
    owner_id,
    sold_by,
    sales,
    cash,
    methods,
    voided,
}: {
    date: string;
    /** Whose sales; null for every owner's. */
    owner_id: string | null;
    /** Not `owner`: that is the shared prop of who is signed in. */
    sold_by: string;
    sales: Sale[];
    cash: Money;
    methods: MethodTotal[];
    voided: Money;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const amounts: [string, ReactNode][] = [
        ['Cash', cash.text],
        ...methods.map((m): [string, ReactNode] => [
            m.name,
            <MethodFigure total={m} within={{ day: date, owner: owner_id }} />,
        ]),
        ['Voided', voided.text],
    ];

    return (
        <>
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
            <dl className="grid grid-cols-[repeat(auto-fit,minmax(7rem,1fr))] gap-3 rounded-xl border bg-card p-4 shadow-xs">
                {amounts.map(([label, amount], i) => (
                    <div key={i}>
                        <dt className="text-sm text-muted-foreground">
                            {label}
                        </dt>
                        <dd className="text-lg font-semibold tabular-nums">
                            {amount}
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
        </>
    );
}

NoShiftSales.layout = { title: 'Sales with no shift', section: 'sales' };
