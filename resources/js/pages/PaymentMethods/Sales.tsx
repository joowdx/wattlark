import { usePage } from '@inertiajs/react';
import DataTable from '@/components/DataTable';
import type { Column } from '@/components/DataTable';
import Empty from '@/components/Empty';
import LateTimes from '@/components/LateTimes';
import OwnerMark from '@/components/OwnerMark';
import SaleMarks from '@/components/SaleMarks';
import SalesHeader from '@/components/SalesHeader';
import SetupPicture from '@/components/SetupPicture';
import { DayTime } from '@/components/ShopTime';
import StatTile from '@/components/StatTile';
import { withDevice } from '@/lib/labels';
import { orderTitle } from '@/lib/queue';
import { paymentPhotos } from '@/lib/routes';
import { salesLayout } from '@/lib/sales';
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
            <SalesHeader
                current="shifts"
                title={`${method.name} sales`}
                picture={<SetupPicture page="payment-methods" />}
                now={withinText(filters, attendant)}
                about={daysText(filters)}
            />
            {at_closing && at_closing.minor !== total.minor && (
                <p>
                    The total was {at_closing.text} at closing. Sales arrived or
                    were voided since.
                </p>
            )}
            {sales.length === 0 ? (
                <Empty>No {method.name} sales here.</Empty>
            ) : (
                <SalesTable sales={sales} total={total} tz={tz} />
            )}
        </>
    );
}

MethodSales.layout = salesLayout('shifts', 'Sales by payment method');

function withinText(
    { shift, day }: MethodSalesFilters,
    attendant: string | null,
): string {
    if (day) {
        return 'With no shift';
    }

    if (!attendant) {
        return 'In all shifts and without one';
    }

    return `In ${attendant}'s ${shift ? 'shift' : 'shifts'}`;
}

/** The days on a line of their own: nothing else on the page says them. */
function daysText({ day, from, to }: MethodSalesFilters): string {
    const between = from && to && `${from} to ${to}`;
    const days =
        day ?? (between || (from && `From ${from}`) || (to && `Until ${to}`));

    return days ? `${days}, without voids.` : 'Voided sales are left out.';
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
    const columns: Column<MethodSale>[] = [
        {
            key: 'time',
            label: 'Time',
            cell: (sale) => <TakenAt sale={sale} tz={tz} />,
        },
        {
            key: 'reference',
            label: 'Reference',
            cell: (sale) => (
                <span className="flex flex-wrap items-center gap-2">
                    {(sale.taken ?? sale).reference}
                    {sale.taken ? (
                        <SaleMarks
                            brief
                            sale={sale.taken}
                            id={sale.taken.id}
                            photos={paymentPhotos}
                        />
                    ) : (
                        <SaleMarks brief sale={sale} id={sale.id} />
                    )}
                </span>
            ),
        },
        {
            key: 'sold-by',
            label: 'Taken by',
            cell: (sale) => {
                const { device, by_owner } = sale.taken ?? sale;

                return (
                    <span className="flex flex-wrap items-center gap-2">
                        {withDevice(sale.taken?.by ?? sale.recorded_by, device)}
                        {by_owner && <OwnerMark />}
                    </span>
                );
            },
        },
        {
            key: 'account',
            label: 'Account',
            cell: ({ account }) => account && accountShown(account),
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
            <dl className="self-start">
                <StatTile
                    label={`Total of ${sales.length === 1 ? '1 sale' : `${sales.length} sales`}`}
                    value={total.text}
                />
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

/** When the money was taken. */
function TakenAt({ sale, tz }: { sale: MethodSale; tz: string }) {
    const { ts_ms, arrived_ms, time_certain } = sale.taken ?? sale;

    return (
        <>
            <DayTime ms={ts_ms} tz={tz} />
            <LateTimes
                ms={ts_ms}
                arrivedMs={arrived_ms}
                certain={time_certain}
            />
            {sale.taken && sale.order && (
                <span className="block text-sm text-muted-foreground">
                    {orderTitle(sale.order)}, paid later
                </span>
            )}
        </>
    );
}

/** What the customer of a sale was shown to pay to. */
const accountShown = (account: NonNullable<MethodSale['account']>) =>
    'number' in account
        ? account.number
        : `${account.bank}, ends in ${account.end}`;
