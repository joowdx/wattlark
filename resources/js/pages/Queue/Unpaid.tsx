import DataTable from '@/components/DataTable';
import type { Column } from '@/components/DataTable';
import Empty from '@/components/Empty';
import OrderLink from '@/components/OrderLink';
import { VoidBadge } from '@/components/OrderRow';
import PageHeader from '@/components/PageHeader';
import QueueTabs from '@/components/QueueTabs';
import StatTile from '@/components/StatTile';
import { TakePaymentButton } from '@/components/TakePayment';
import { Badge } from '@/components/ui/badge';
import { useQueueNews } from '@/hooks/useLiveShop';
import { useNow } from '@/hooks/useNow';
import { isSomeOut, whereText } from '@/lib/queueParts';
import { shortSpanText } from '@/lib/time';
import type { Money, Queue, Till, UnpaidRow } from '@/types';

/** The orders nobody paid yet, and how much is owed in all (014 AS8-9). */
export default function Unpaid({
    orders,
    total,
    till,
    queues = [],
    server_now_ms,
}: {
    /** The oldest first. */
    orders: UnpaidRow[];
    total: Money;
    till: Till;
    /** All of the shop, the removed ones too. */
    queues?: Queue[];
    server_now_ms: number;
}) {
    const now = useNow(server_now_ms);
    useQueueNews([
        'orders',
        'total',
        'till',
        'queues',
        'server_now_ms',
        'unpaidOrders',
    ]);

    const columns: Column<UnpaidRow>[] = [
        {
            key: 'order',
            label: 'Order',
            cell: (order) => <OrderLink order={order} />,
        },
        {
            key: 'amount',
            label: 'Amount',
            align: 'end',
            cell: ({ owed }) => (
                <span className="font-semibold tabular-nums">{owed?.text}</span>
            ),
        },
        {
            key: 'age',
            label: 'Sold',
            cell: ({ sold_ms }) => `${shortSpanText(now - sold_ms)} ago`,
        },
        {
            key: 'by',
            label: 'Sold by',
            cell: ({ sold_by }) => (
                <span className="wrap-anywhere">{sold_by}</span>
            ),
        },
        {
            key: 'stage',
            label: 'Where it is',
            long: true,
            cell: (order) => (
                <span className="flex flex-wrap items-center gap-2">
                    {order.released
                        ? 'Released without payment'
                        : whereText(order, queues)}
                    {isSomeOut(order) && (
                        <Badge variant="outline">Some released</Badge>
                    )}
                    {order.void && <VoidBadge state={order.void} />}
                </span>
            ),
        },
        {
            key: 'pay',
            label: '',
            long: true,
            cell: (order) => <TakePaymentButton order={order} till={till} />,
        },
    ];

    return (
        <div className="flex flex-col gap-7">
            <PageHeader label="Queue" title="Not paid" />
            <QueueTabs current="unpaid" />
            {orders.length > 0 ? (
                <>
                    <dl className="grid grid-cols-[repeat(auto-fit,minmax(8.75rem,14rem))] gap-3 phone:grid-cols-2">
                        <StatTile label="Total owed" value={total.text} />
                        <StatTile label="Orders" value={orders.length} />
                    </dl>
                    <DataTable
                        label="Not paid"
                        rows={orders}
                        rowKey={({ id }) => id}
                        columns={columns}
                    />
                </>
            ) : (
                <Empty>Every order is paid.</Empty>
            )}
        </div>
    );
}

Unpaid.layout = { title: 'Not paid', section: 'queue', tint: '#3D2F7A' };
