import OrderRow from '@/components/OrderRow';
import StageSign from '@/components/StageSign';
import { Button } from '@/components/ui/button';
import { lastReleaseOf, partsOf, shownOf } from '@/lib/queueParts';
import type { Part } from '@/lib/queueParts';
import { dayText, localDate } from '@/lib/time';
import type { OrderRow as Order, Queue } from '@/types';

/** The orders released today below the queue, the last one first, and earlier ones when asked for (021 FR-023). */
export default function ReleasedGroup({
    today,
    earlier,
    still = [],
    loading,
    part,
    queues,
    now,
    tz,
    onEarlier,
    onOpen,
}: {
    today: Order[];
    /** Those of the last 30 days, once they are there. */
    earlier?: Order[];
    /** Those with nothing left in this part, but something in another (028 AS4-6). */
    still?: Order[];
    /** They were asked for. */
    loading: boolean;
    part: Part;
    queues: Queue[];
    now: number;
    tz: string;
    onEarlier: () => void;
    onOpen: (order: Order) => void;
}) {
    const releasedMs = (order: Order) =>
        lastReleaseOf(order, part)?.ms ?? order.since_ms;
    const isToday = (order: Order) =>
        localDate(releasedMs(order), tz) === localDate(now, tz);
    const orders = [...(earlier ?? today), ...still]
        .filter((order) => partsOf(order).includes(part))
        .toSorted((a, b) => releasedMs(b) - releasedMs(a));

    return (
        <section
            data-stage="released"
            aria-labelledby="stage-released"
            className="flex flex-col gap-3"
        >
            <h2
                id="stage-released"
                className="flex items-center gap-3 text-xl leading-tight font-bold tracking-[-.03em]"
            >
                <StageSign stage="released" />
                <span>
                    {earlier || !still.every(isToday)
                        ? 'Released'
                        : 'Released today'}{' '}
                    <span className="text-muted-foreground tabular-nums">
                        {orders.length}
                    </span>
                </span>
            </h2>
            {orders.length === 0 && (
                <p className="text-muted-foreground">
                    {earlier
                        ? 'Nothing released in the last 30 days.'
                        : 'Nothing released today.'}
                </p>
            )}
            {byDay(orders, releasedMs, tz).map(({ day, orders: ofDay }) => (
                <div key={day} className="flex flex-col gap-2">
                    {earlier && (
                        <h3 className="font-bold text-muted-foreground">
                            {day === localDate(now, tz)
                                ? 'Today'
                                : dayText(releasedMs(ofDay[0]), tz)}
                        </h3>
                    )}
                    <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(17rem,100%),1fr))] gap-x-5 gap-y-2">
                        {ofDay.map((order) => (
                            <li key={order.id}>
                                <OrderRow
                                    order={order}
                                    part={part}
                                    queues={queues}
                                    here={shownOf(order, part, queues)}
                                    machines={[]}
                                    now={now}
                                    tz={tz}
                                    onOpen={() => onOpen(order)}
                                />
                            </li>
                        ))}
                    </ul>
                </div>
            ))}
            {!earlier && (
                <Button
                    variant="outline"
                    className="self-start"
                    disabled={loading}
                    onClick={onEarlier}
                >
                    {loading ? 'Loading…' : 'Show earlier'}
                </Button>
            )}
        </section>
    );
}

/** The orders by the shop's day of their release, in the order they are in. */
function byDay(
    orders: Order[],
    releasedMs: (order: Order) => number,
    tz: string,
) {
    const days: { day: string | null; orders: Order[] }[] = [];

    for (const order of orders) {
        const day = localDate(releasedMs(order), tz);

        if (days.at(-1)?.day === day) {
            days.at(-1)!.orders.push(order);
        } else {
            days.push({ day, orders: [order] });
        }
    }

    return days;
}
