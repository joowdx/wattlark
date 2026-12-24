import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import Empty from '@/components/Empty';
import OrderSheet from '@/components/OrderSheet';
import PageHeader from '@/components/PageHeader';
import QueueGroups from '@/components/QueueGroups';
import StepDone from '@/components/StepDone';
import { useQueueNews } from '@/hooks/useLiveShop';
import { useNow } from '@/hooks/useNow';
import type { Flash, QueuePage, SharedProps } from '@/types';

/** The shop's orders by stage, and their steps (014 US2). */
export default function Queue({ orders, machines, server_now_ms }: QueuePage) {
    const { props, url, flash } = usePage<SharedProps>();
    const now = useNow(server_now_ms);
    const [open, setOpen] = useState(() =>
        new URLSearchParams(url.split('?')[1]).get('order'),
    );
    const order = orders.find((o) => o.id === open);
    const { step } = flash as Flash;
    const tz = props.currentShop?.time_zone ?? 'UTC';
    useQueueNews(['orders', 'machines', 'server_now_ms']);

    return (
        <div className="flex flex-col gap-7">
            <PageHeader label="The shop" title="Queue" />
            {step && <StepDone key={step.undoes ?? step.text} step={step} />}
            {orders.length === 0 ? (
                <Empty>Nothing in the queue.</Empty>
            ) : (
                <QueueGroups
                    orders={orders}
                    machines={machines}
                    now={now}
                    onOpen={({ id }) => setOpen(id)}
                />
            )}
            {order && (
                <OrderSheet
                    key={order.id}
                    order={order}
                    orders={orders}
                    machines={machines}
                    now={now}
                    tz={tz}
                    onClose={() => setOpen(null)}
                />
            )}
        </div>
    );
}

Queue.layout = { title: 'Queue', section: 'queue', tint: '#3d2f7a' };
