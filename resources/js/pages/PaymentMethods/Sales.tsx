import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import DataTable from '@/components/DataTable';
import type { Column } from '@/components/DataTable';
import Heading from '@/components/Heading';
import LateTimes from '@/components/LateTimes';
import OwnerMark from '@/components/OwnerMark';
import SaleMarks from '@/components/SaleMarks';
import SalesNav from '@/components/SalesNav';
import { ShopTime } from '@/components/ShopTime';
import { withDevice } from '@/lib/labels';
import type {
    MethodSale,
    MethodSalesFilters,
    Money,
    SharedProps,
} from '@/types';

/** The sales behind one method's total, to compare with the account's own list (015 AS4-5). */
export default function MethodSales({
    method,
    filters,
    attendant,
    total,
    at_closing,
    sales,
}: {
    method: { id: string; name: string };
    filters: MethodSalesFilters;
    /** Whose shift or shifts, if one attendant's. */
    attendant: string | null;
    total: Money;
    /** For a closed shift: what the total was then. */
    at_closing: Money | null;
    sales: MethodSale[];
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;

    return (
        <>
            <SalesNav current="shifts" />
            <Heading
                title={`${method.name} sales`}
                description={`${withinText(filters, attendant)} Voided sales are left out.`}
            />
            {at_closing && at_closing.minor !== total.minor && (
                <p className="text-sm">
                    The total was {at_closing.text} at closing. Sales arrived or
                    were voided since.
                </p>
            )}
            {sales.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                    No {method.name} sales here.
                </p>
            ) : (
                <SalesTable sales={sales} total={total} tz={tz} />
            )}
        </>
    );
}

MethodSales.layout = { title: 'Sales by payment method', section: 'sales' };

function withinText(filters: MethodSalesFilters, attendant: string | null) {
    const { shift, day, from, to } = filters;

    if (shift) {
        return `In ${attendant}'s shift.`;
    }

    if (day) {
        return `With no shift, ${day}.`;
    }

    const shifts = attendant
        ? `In ${attendant}'s shifts`
        : 'In all shifts and without one';

    return `${[shifts, daysText(from, to)].filter(Boolean).join(', ')}.`;
}

function daysText(from: string | null, to: string | null): string | null {
    if (from && to) {
        return `${from} to ${to}`;
    }

    return from ? `from ${from}` : to && `until ${to}`;
}

function SalesTable({
    sales,
    total,
    tz,
}: {
    sales: MethodSale[];
    total: Money;
    tz: string;
}) {
    const [nowMs] = useState(() => Date.now());
    const columns: Column<MethodSale>[] = [
        {
            key: 'time',
            label: 'Time',
            cell: (sale) => <SoldAt sale={sale} tz={tz} nowMs={nowMs} />,
        },
        {
            key: 'reference',
            label: 'Reference',
            cell: (sale) => (
                <span className="flex flex-wrap items-center gap-2">
                    {sale.reference}
                    <SaleMarks brief sale={sale} id={sale.id} />
                </span>
            ),
        },
        {
            key: 'sold-by',
            label: 'Sold by',
            cell: (sale) => (
                <span className="flex flex-wrap items-center gap-2">
                    {withDevice(sale.recorded_by, sale.device)}
                    {sale.by_owner && <OwnerMark />}
                </span>
            ),
        },
        {
            key: 'account',
            label: 'Account',
            cell: ({ account }) =>
                account ? `${account.bank}, ends in ${account.end}` : '',
        },
        {
            key: 'amount',
            label: 'Amount',
            align: 'end',
            cell: (sale) => (
                <span className="tabular-nums">{sale.total.text}</span>
            ),
        },
    ];

    return (
        <>
            <dl className="rounded-xl border bg-card p-4 shadow-xs">
                <dt className="text-sm text-muted-foreground">
                    Total of{' '}
                    {sales.length === 1 ? '1 sale' : `${sales.length} sales`}
                </dt>
                <dd className="text-lg font-semibold tabular-nums">
                    {total.text}
                </dd>
            </dl>
            <DataTable
                label="Sales"
                rows={sales}
                rowKey={(sale) => sale.id}
                columns={columns}
            />
        </>
    );
}

function SoldAt({
    sale,
    tz,
    nowMs,
}: {
    sale: MethodSale;
    tz: string;
    nowMs: number;
}) {
    return (
        <>
            <ShopTime
                ms={sale.ts_ms}
                tz={tz}
                seconds={false}
                showZone={false}
                nowMs={nowMs}
            />
            <LateTimes
                ms={sale.ts_ms}
                arrivedMs={sale.arrived_ms}
                certain={sale.time_certain}
            />
        </>
    );
}
