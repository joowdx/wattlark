import { Link } from '@inertiajs/react';
import { useState } from 'react';
import Bought from '@/components/Bought';
import FormOverlay from '@/components/FormOverlay';
import NameForm from '@/components/NameForm';
import { OwedBadge, VoidBadge } from '@/components/OrderRow';
import OrderStages from '@/components/OrderStages';
import OrderSteps from '@/components/OrderSteps';
import PageHeader from '@/components/PageHeader';
import PhotoChanges from '@/components/PhotoChanges';
import QueueTabs from '@/components/QueueTabs';
import Releases from '@/components/Releases';
import SaleList from '@/components/SaleList';
import SectionHeading from '@/components/SectionHeading';
import { TakePaymentButton } from '@/components/TakePayment';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useQueueNews } from '@/hooks/useLiveShop';
import { PANEL } from '@/lib/look';
import { orderInQueue, momentText } from '@/lib/queue';
import { isSomeOut } from '@/lib/queueParts';
import { noShiftSales, shifts } from '@/lib/routes';
import { localDate } from '@/lib/time';
import type { OrderRow, OrderStep, Queue, RunRow, Sale, Till } from '@/types';

const LINK =
    'inline-flex min-h-11 items-center font-semibold underline underline-offset-4';

/** One order: where it is, its sale, and every step marked on it (014 AS5-3). */
export default function OrderPage({
    order,
    sale,
    steps,
    till,
    shop_id,
    time_zone: tz,
    can_mark,
    queues = [],
    server_now_ms,
}: {
    order: OrderRow;
    sale: Sale;
    /** The oldest first. */
    steps: OrderStep[];
    till: Till;
    shop_id: string;
    time_zone: string;
    /** The queue still opens it. */
    can_mark: boolean;
    /** All of the shop, the removed ones too. */
    queues?: Queue[];
    server_now_ms: number;
}) {
    const [naming, setNaming] = useState(false);
    useQueueNews([
        'order',
        'sale',
        'steps',
        'till',
        'can_mark',
        'queues',
        'server_now_ms',
        'unpaidOrders',
    ]);

    return (
        <div className="flex flex-col gap-7">
            <PageHeader label="Queue" title={`Order ${order.number}`}>
                <div className="flex flex-wrap items-center gap-3">
                    <span className="text-xl font-bold wrap-anywhere">
                        {order.name ?? 'No name'}
                    </span>
                    <Button
                        variant="outline"
                        size="sm"
                        aria-label="Change the name"
                        onClick={() => setNaming(true)}
                    >
                        Change
                    </Button>
                </div>
                <p className="mt-2 flex flex-wrap items-center gap-2">
                    <OrderStages order={order} queues={queues} />
                    {isSomeOut(order) && (
                        <Badge variant="outline">Some released</Badge>
                    )}
                    {order.owed && <OwedBadge owed={order.owed} />}
                    {order.void && <VoidBadge state={order.void} />}
                </p>
            </PageHeader>
            <QueueTabs />
            <section className={PANEL}>
                <SectionHeading id="bought">Bought</SectionHeading>
                <div className="mt-3">
                    <div className="max-w-96">
                        <Bought
                            items={order.items}
                            labelledBy="bought"
                            tz={tz}
                        />
                    </div>
                    <PhotoChanges sale={sale} tz={tz} />
                </div>
            </section>
            {order.runs.length > 0 && (
                <section className={PANEL}>
                    <SectionHeading id="runs">Washes and dries</SectionHeading>
                    <ul
                        aria-labelledby="runs"
                        className="mt-3 flex flex-col divide-y"
                    >
                        {order.runs.map((run) => (
                            <li key={`${run.kind}${run.no}`} className="py-2">
                                <span className="font-semibold">
                                    {run.item}
                                </span>
                                <span className="block text-sm text-muted-foreground">
                                    {runLine(run, server_now_ms, tz)}
                                </span>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            {order.releases.length > 0 && (
                <div className={PANEL}>
                    <Releases order={order} now={server_now_ms} tz={tz} />
                </div>
            )}
            {can_mark && (
                <Link href={orderInQueue(shop_id, order.id)} className={LINK}>
                    Mark a step
                </Link>
            )}
            <section className="flex flex-col gap-3">
                <SectionHeading>Sale</SectionHeading>
                {/* This is the page its order's link goes to, and what changed is said above. */}
                <SaleList
                    sales={[{ ...sale, order: null, photo_changes: [] }]}
                    tz={tz}
                    allVoids
                    showPlace
                />
                {order.owed && (
                    <div>
                        <TakePaymentButton order={order} till={till} />
                    </div>
                )}
                <SalePlace sale={sale} shopId={shop_id} tz={tz} />
            </section>
            <section className="flex flex-col gap-3">
                <SectionHeading note="The oldest first.">Steps</SectionHeading>
                <OrderSteps order={order} steps={steps} tz={tz} />
            </section>
            {naming && (
                <FormOverlay
                    title={`Order ${order.number}`}
                    onClose={() => setNaming(false)}
                >
                    <NameForm order={order} />
                </FormOverlay>
            )}
        </div>
    );
}

OrderPage.layout = ({ order }: { order: OrderRow }) => ({
    title: `Order ${order.number}`,
    section: 'queue',
    tint: '#3D2F7A',
});

/** Where a wash or a dry is, or was. */
function runLine(run: RunRow, now: number, tz: string): string {
    const machine = run.machine?.name;
    const since =
        run.put_in_ms === null ? '' : momentText(run.put_in_ms, now, tz);

    switch (run.state) {
        case 'waiting':
            return 'Waits for a machine';
        case 'in':
            return `In ${machine} since ${since}`;
        case 'out':
            return `Was in ${machine} from ${since}`;
        case 'not_done':
            return run.reason ? `Not done: ${run.reason}` : 'Not done';
    }
}

/** The way to the page that counts this sale. */
function SalePlace({
    sale,
    shopId,
    tz,
}: {
    sale: Sale;
    shopId: string;
    tz: string;
}) {
    const day = localDate(sale.ts_ms, tz);

    if (sale.place) {
        return (
            <Link
                href={shifts.show.url(sale.place.shift_id)}
                className={`${LINK} self-start`}
            >
                Open {sale.place.attendant}'s shift
            </Link>
        );
    }

    return (
        day && (
            <Link
                href={noShiftSales.show.url(shopId, day)}
                className={`${LINK} self-start`}
            >
                Open that day's sales with no shift
            </Link>
        )
    );
}
