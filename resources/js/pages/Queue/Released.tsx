import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import DataTable from '@/components/DataTable';
import type { Column } from '@/components/DataTable';
import DateField from '@/components/DateField';
import Empty from '@/components/Empty';
import Field from '@/components/Field';
import Filters from '@/components/Filters';
import OrderLink from '@/components/OrderLink';
import PageHeader from '@/components/PageHeader';
import QueueTabs from '@/components/QueueTabs';
import { DayTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import { useQueueNews } from '@/hooks/useLiveShop';
import { withDevice } from '@/lib/labels';
import { releasedOrders } from '@/lib/routes';
import type { OrderRow, SharedProps } from '@/types';

type Asked = { day: string; released_by: string };

/** The orders given back on a day, and who gave them back (014 AS5-4). */
export default function Released({
    orders,
    people,
    filters,
    fields,
}: {
    /** The last one first. */
    orders: OrderRow[];
    people: { id: string; username: string }[];
    server_now_ms: number;
    filters: Asked;
    /** Why a filter was refused. */
    fields: Partial<Asked>;
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const tz = currentShop?.time_zone ?? 'UTC';
    const refused = Object.keys(fields).length > 0;
    useQueueNews(['orders']);

    const columns: Column<OrderRow>[] = [
        {
            key: 'order',
            label: 'Order',
            cell: (order) => <OrderLink order={order} />,
        },
        {
            key: 'time',
            label: 'When',
            cell: ({ released }) =>
                released && <DayTime ms={released.ms} tz={tz} />,
        },
        {
            key: 'by',
            label: 'Who',
            cell: ({ released }) =>
                released && (
                    <span className="wrap-anywhere">
                        {withDevice(released.by, released.device)}
                    </span>
                ),
        },
        {
            key: 'note',
            label: 'Note',
            long: true,
            cell: noteText,
        },
    ];

    return (
        <div className="flex flex-col gap-7">
            <PageHeader label="Queue" title="Released" />
            <QueueTabs current="released" />
            <FilterForm
                key={JSON.stringify(filters)}
                shopId={currentShop?.id ?? ''}
                people={people}
                filters={filters}
                fields={fields}
            />
            {orders.length > 0 ? (
                <DataTable
                    label="Released"
                    rows={orders}
                    rowKey={({ id }) => id}
                    columns={columns}
                />
            ) : (
                !refused && <Empty>No order was released.</Empty>
            )}
        </div>
    );
}

Released.layout = { title: 'Released', section: 'queue', tint: '#3d2f7a' };

/** Why it went before it was ready or without payment, and what is still owed. */
function noteText({ released, owed }: OrderRow): string {
    const early = released?.early && 'Released early';
    const why = released?.reason;
    const how = early || (why && 'Released without payment');
    const note = why ? `${how}: ${why}.` : early && `${early}.`;

    return [note, owed && `Not paid ${owed.text}.`].filter(Boolean).join(' ');
}

function FilterForm({
    shopId,
    people,
    filters,
    fields,
}: {
    shopId: string;
    people: { id: string; username: string }[];
    filters: Asked;
    fields: Partial<Asked>;
}) {
    const [day, setDay] = useState(filters.day);
    const [processing, setProcessing] = useState(false);
    const action = releasedOrders.index.url(shopId);

    return (
        <Filters
            action={action}
            method="get"
            onSubmit={(e) => {
                e.preventDefault();
                const asked = [...new FormData(e.currentTarget)].filter(
                    ([, value]) => value !== '',
                );
                router.get(action, Object.fromEntries(asked), {
                    onStart: () => setProcessing(true),
                    onFinish: () => setProcessing(false),
                });
            }}
        >
            <DateField
                id="filter-day"
                name="day"
                label="Day"
                placeholder="Today"
                value={day}
                onChange={setDay}
                error={fields.day}
            />
            <Field
                id="filter-by"
                label="Released by"
                className="min-[821px]:w-52"
                error={fields.released_by}
            >
                <Choice
                    id="filter-by"
                    name="released_by"
                    defaultValue={filters.released_by}
                    options={[
                        { value: '', label: 'Anyone' },
                        ...people.map(({ id, username }) => ({
                            value: id,
                            label: username,
                        })),
                    ]}
                />
            </Field>
            <Button type="submit" variant="outline" disabled={processing}>
                Show
            </Button>
        </Filters>
    );
}
