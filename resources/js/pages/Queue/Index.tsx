import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import OrderSheet from '@/components/OrderSheet';
import PageHeader from '@/components/PageHeader';
import QueueChecks from '@/components/QueueChecks';
import QueueGroups from '@/components/QueueGroups';
import QueueTabs from '@/components/QueueTabs';
import StepDone from '@/components/StepDone';
import { useQueueNews } from '@/hooks/useLiveShop';
import { useNow } from '@/hooks/useNow';
import { isFound } from '@/lib/queue';
import { refresh } from '@/lib/refresh';
import type { Flash, QueuePage, SharedProps } from '@/types';

const SHOWN = [
    'orders',
    'machines',
    'to_check',
    'till',
    'server_now_ms',
    'unpaidOrders',
];

/** The shop's orders by stage, their steps, and the search (014 US2, US3). */
export default function Queue({
    orders,
    machines,
    to_check,
    till,
    server_now_ms,
    released,
}: QueuePage) {
    const { props, url, flash } = usePage<SharedProps>();
    const now = useNow(server_now_ms);
    const [open, setOpen] = useState(() =>
        new URLSearchParams(url.split('?')[1]).get('order'),
    );
    const [query, setQuery] = useState('');
    const searching = query.trim() !== '';
    const all = [...orders, ...(released ?? [])];
    const order = all.find((o) => o.id === open);
    const found = searching ? all.filter((o) => isFound(o, query)) : orders;
    // Another device may have released the order that is open here.
    const gone = open !== null && !orders.some((o) => o.id === open);
    const looksBack = searching || gone;
    const missing = looksBack && released === undefined;
    const { step } = flash as Flash;
    const tz = props.currentShop?.time_zone ?? 'UTC';
    useQueueNews(looksBack ? [...SHOWN, 'released'] : SHOWN);
    // What is typed stays in the browser: only the released orders are asked for.
    useEffect(() => {
        if (missing) {
            refresh(['released']);
        }
    }, [missing]);

    return (
        <div className="flex flex-col gap-7">
            <PageHeader label="The shop" title="Queue" />
            <QueueTabs current="queue" />
            {step && <StepDone key={step.undoes ?? step.text} step={step} />}
            <Field
                id="search"
                type="search"
                label="Number or name"
                className="max-w-sm"
                autoComplete="off"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
            />
            <p aria-live="polite" className="sr-only">
                {searching && !missing && `${found.length} found`}
            </p>
            {!searching && <QueueChecks checks={to_check} tz={tz} />}
            {found.length === 0 ? (
                <Empty>
                    {searching ? nothingText(missing) : 'Nothing in the queue.'}
                </Empty>
            ) : (
                <QueueGroups
                    orders={found}
                    machines={machines}
                    now={now}
                    tz={tz}
                    onOpen={({ id }) => setOpen(id)}
                />
            )}
            {order && (
                <OrderSheet
                    key={order.id}
                    order={order}
                    orders={orders}
                    machines={machines}
                    till={till}
                    now={now}
                    tz={tz}
                    onClose={() => setOpen(null)}
                />
            )}
        </div>
    );
}

const nothingText = (missing: boolean) =>
    missing ? 'Looking in the released orders…' : 'No order found.';

Queue.layout = { title: 'Queue', section: 'queue', tint: '#3D2F7A' };
