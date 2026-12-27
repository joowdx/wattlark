import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import OrderSheet from '@/components/OrderSheet';
import PageHeader from '@/components/PageHeader';
import QueueChecks from '@/components/QueueChecks';
import QueueGroups from '@/components/QueueGroups';
import QueueParts from '@/components/QueueParts';
import QueueTabs from '@/components/QueueTabs';
import ReleasedGroup from '@/components/ReleasedGroup';
import type { StartWith } from '@/components/StepButton';
import StepDone from '@/components/StepDone';
import { useQueueNews } from '@/hooks/useLiveShop';
import { useNow } from '@/hooks/useNow';
import { onSaleNow } from '@/lib/offers';
import { LAUNDRY } from '@/lib/orderThings';
import { isFound } from '@/lib/queue';
import { isPartOut, partName, partsOf, tabsOf } from '@/lib/queueParts';
import type { Part } from '@/lib/queueParts';
import { refresh } from '@/lib/refresh';
import type { Flash, OrderRow, QueuePage, SharedProps } from '@/types';

const SHOWN = [
    'orders',
    'released_today',
    'queues',
    'machines',
    'to_check',
    'till',
    'items',
    'families',
    'server_now_ms',
    'unpaidOrders',
];

type Open = { id: string; startWith?: StartWith };

/** The shop's orders by stage, their steps, and the search (014 US2, US3; 021 US4). */
export default function Queue({
    orders,
    released_today,
    queues,
    machines,
    to_check,
    till,
    server_now_ms,
    photo_limit,
    items,
    families,
    released,
}: QueuePage) {
    const { props, url, flash } = usePage<SharedProps>();
    const now = useNow(server_now_ms);
    const [address, asked = ''] = url.split('?');
    const params = new URLSearchParams(asked);
    const [open, setOpen] = useState<Open | null>(() => {
        const id = params.get('order');

        return id === null ? null : { id };
    });
    const [chosen, setChosen] = useState<Part>(
        () => params.get('in') ?? LAUNDRY,
    );
    const tabs = tabsOf(queues, orders);
    const part = tabs.includes(chosen) ? chosen : LAUNDRY;
    const [earlier, setEarlier] = useState(false);
    const [query, setQuery] = useState('');
    const searching = query.trim() !== '';
    const waiting = new Set(orders.map((o) => o.id));
    // One put back in the queue may still be among those read before.
    const back = (released ?? released_today).filter((o) => !waiting.has(o.id));
    const all = [...orders, ...back];
    const order = all.find((o) => o.id === open?.id);
    const found = searching ? all.filter((o) => isFound(o, query)) : [];
    const inPart = orders.filter((o) => partsOf(o).includes(part));
    const shown = inPart.filter((o) => !isPartOut(o, part));
    // Another device may have released the order that is open here.
    const gone = open !== null && !waiting.has(open.id);
    const looksBack = searching || gone || earlier;
    const missing = looksBack && released === undefined;
    const { step } = flash as Flash;
    const tz = props.currentShop?.time_zone ?? 'UTC';
    useQueueNews(looksBack ? [...SHOWN, 'released'] : SHOWN);
    const askedFor = useRef(false);
    // What is typed stays in the browser: only the released orders are asked for.
    // They are asked for once, and again when a step has taken them away.
    useEffect(() => {
        if (looksBack && (missing || !askedFor.current)) {
            refresh(['released']);
        }

        askedFor.current = looksBack;
    }, [looksBack, missing]);
    const show = (address: string) =>
        router.replace({
            url: address,
            preserveScroll: true,
            preserveState: true,
            preserveFlash: true,
        });
    const addressOf = (part: Part) =>
        part === LAUNDRY ? address : `${address}?in=${part}`;
    const close = () => {
        setOpen(null);

        // Opened from another page, it would open again with every reload.
        if (params.has('order')) {
            show(addressOf(part));
        }
    };
    const choose = (part: Part) => {
        setChosen(part);
        show(addressOf(part));
    };
    const onOpen = ({ id }: OrderRow, startWith?: StartWith) =>
        setOpen({ id, startWith });
    const list = { queues, machines, now, tz, onOpen };
    const queue = (
        <>
            {shown.length === 0 ? (
                <Empty>
                    {tabs.length > 1
                        ? `Nothing is waiting in ${partName(part, queues)}.`
                        : 'Nothing in the queue.'}
                </Empty>
            ) : (
                <QueueGroups orders={shown} part={part} {...list} />
            )}
            <ReleasedGroup
                today={released_today}
                earlier={
                    earlier
                        ? released?.filter((o) => !waiting.has(o.id))
                        : undefined
                }
                loading={earlier}
                still={inPart.filter((o) => isPartOut(o, part))}
                part={part}
                queues={queues}
                now={now}
                tz={tz}
                onEarlier={() => setEarlier(true)}
                onOpen={onOpen}
            />
        </>
    );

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
            {searching &&
                (found.length === 0 ? (
                    <Empty>{nothingText(missing)}</Empty>
                ) : (
                    <QueueGroups
                        orders={found}
                        saysParts={tabs.length > 1}
                        {...list}
                    />
                ))}
            {!searching &&
                (tabs.length > 1 ? (
                    <QueueParts
                        part={part}
                        parts={tabs}
                        queues={queues}
                        orders={orders}
                        onPart={choose}
                    >
                        {queue}
                    </QueueParts>
                ) : (
                    queue
                ))}
            {order && (
                <OrderSheet
                    key={order.id}
                    order={order}
                    orders={orders}
                    queues={queues}
                    machines={machines}
                    onSale={onSaleNow(items, families)}
                    till={till}
                    photoLimit={photo_limit}
                    now={now}
                    tz={tz}
                    startWith={open?.startWith}
                    onClose={close}
                />
            )}
        </div>
    );
}

const nothingText = (missing: boolean) =>
    missing ? 'Looking in the released orders…' : 'No order found.';

Queue.layout = { title: 'Queue', section: 'queue', tint: '#3D2F7A' };
