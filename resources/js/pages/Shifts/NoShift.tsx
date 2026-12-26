import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { MethodFigure, TakenFigure } from '@/components/MethodTotals';
import OfflineNotice from '@/components/OfflineNotice';
import SaleList from '@/components/SaleList';
import { EarlierOrders } from '@/components/ShiftOrders';
import SalesHeader from '@/components/SalesHeader';
import SalesPicture from '@/components/SalesPicture';
import StatTile from '@/components/StatTile';
import { salesLayout } from '@/lib/sales';
import type {
    EarlierPayment,
    MethodTotal,
    Money,
    Sale,
    SharedProps,
} from '@/types';

/**
 * The owner's sales of one of the shop's days made with no shift open (011 AS2-6), in the order rung
 * up, with each void and a way to ask for one.
 */
export default function NoShiftSales({
    date,
    owner_id,
    sold_by,
    sales,
    earlier,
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
    /** Paid on this day for orders sold in a shift or on another day. */
    earlier: EarlierPayment[];
    cash: Money;
    methods: MethodTotal[];
    voided: Money;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const within = { day: date, owner: owner_id };
    const amounts: [string, ReactNode][] = [
        ['Cash', <TakenFigure method="cash" total={cash} within={within} />],
        ...methods.map((m): [string, ReactNode] => [
            m.name,
            <MethodFigure total={m} within={within} />,
        ]),
        ['Voided', voided.text],
    ];

    return (
        <>
            <SalesHeader
                current="shifts"
                title="Sales with no shift"
                picture={<SalesPicture page="counter" />}
                now={sold_by ? `${date}, sold by ${sold_by}` : date}
                about={
                    sold_by
                        ? "None of this money went into a shift's drawer."
                        : 'Nothing sold without a shift.'
                }
            />
            <OfflineNotice lastDay={date} />
            <dl className="grid grid-cols-[repeat(auto-fit,minmax(8.75rem,1fr))] gap-3 phone:grid-cols-2">
                {amounts.map(([label, amount], i) => (
                    <StatTile key={i} label={label} value={amount} />
                ))}
            </dl>
            <SaleList
                sales={sales}
                tz={tz}
                allVoids
                empty="No sales without a shift on this day."
            />
            <EarlierOrders payments={earlier} tz={tz} />
        </>
    );
}

NoShiftSales.layout = salesLayout('shifts', 'Sales with no shift');
