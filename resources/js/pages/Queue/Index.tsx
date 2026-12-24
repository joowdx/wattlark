import { router, usePage } from '@inertiajs/react';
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
    const waiting = new Set(orders.map((o) => o.id));
    // One put back in the queue may still be among those read before.
    const back = (released ?? []).filter((o) => !waiting.has(o.id));
    const all = [...orders, ...back];
    const order = all.find((o) => o.id === open);
    const found = searching ? all.filter((o) => isFound(o, query)) : orders;
    // Another device may have released the order that is open here.
    const gone = open !== null && !waiting.has(open);
    const looksBack = searching || gone;
    const missing = looksBack && released === undefined;
    const { step } = flash as Flash;
    const tz = props.currentShop?.time_zone ?? 'UTC';
    useQueueNews(looksBack ? [...SHOWN, 'released'] : SHOWN);
    // What is typed stays in the browser: only the released orders are asked for.
    useEffect(() => {
        if (looksBack) {
            refresh(['released']);
        }
    }, [looksBack]);
    const close = () => {
        setOpen(null);

        // Opened from another page, it would open again with every reload.
        if (url.includes('?')) {
            router.replace({
                url: url.split('?')[0],
                preserveScroll: true,
                preserveState: true,
                preserveFlash: true,
            });
        }
    };

    return (
        <div className="flex flex-col gap-7">
            <PageHeader label="The shop" title="Queue" />
            <QueueTabs current="queue" />
            <StepDone step={step} />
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
                    onClose={close}
                />
            )}
        </div>
    );
}

const nothingText = (missing: boolean) =>
    missing ? 'Looking in the released orders…' : 'No order found.';

Queue.layout = { title: 'Queue', section: 'queue', tint: '#3D2F7A' };
