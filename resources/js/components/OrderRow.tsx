import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useLabels } from '@/lib/labels';
import { spokenOrder, statusLines, VOID_TEXT, waitingNames } from '@/lib/queue';
import { cn } from '@/lib/utils';
import type { Money, OrderRow as Order, QueueMachine } from '@/types';

/** An order in the queue; pressing it opens its sheet. A screen reader gets one sentence. */
export default function OrderRow({
    order,
    machines,
    now,
    tz,
    onOpen,
}: {
    order: Order;
    machines: QueueMachine[];
    now: number;
    tz: string;
    onOpen: () => void;
}) {
    const lines = statusLines(order, machines, useLabels(), now, tz);

    return (
        <Button
            variant="secondary"
            data-order={order.number}
            className="h-auto w-full justify-start gap-4 rounded-[10px] bg-[#1c1c1c] px-4 py-3 text-left font-normal whitespace-normal hover:bg-[#262626]"
            onClick={onOpen}
        >
            <span className="sr-only">{spokenOrder(order, lines)}</span>
            <span aria-hidden="true" className="contents">
                <span className="min-w-12 shrink-0 text-4xl leading-none font-bold tracking-[-.04em] tabular-nums">
                    {order.number}
                </span>
                <span className="flex min-w-0 flex-1 flex-col items-start gap-0.5">
                    {order.name && (
                        <span className="text-base font-semibold wrap-anywhere">
                            {order.name}
                        </span>
                    )}
                    {!order.released && <Names order={order} />}
                    {lines.map(({ shown }, i) => (
                        <span key={i} className="text-sm text-muted-foreground">
                            {shown}
                        </span>
                    ))}
                    {order.owed && <OwedBadge owed={order.owed} />}
                    {order.void && <VoidBadge state={order.void} />}
                </span>
            </span>
        </Button>
    );
}

/** The washes and dries that still wait, in at most two lines. */
function Names({ order }: { order: Order }) {
    const { shown, more } = waitingNames(order);

    return (
        <>
            {shown && (
                <span data-names className="line-clamp-2 text-sm wrap-anywhere">
                    {shown}
                </span>
            )}
            {more > 0 && <span className="text-sm">+{more} more</span>}
        </>
    );
}

export function OwedBadge({ owed }: { owed: Money }) {
    return (
        <Badge variant="outline" className="text-warning">
            Not paid {owed.text}
        </Badge>
    );
}

export function VoidBadge({ state }: { state: NonNullable<Order['void']> }) {
    return (
        <Badge
            variant="outline"
            className={cn(state === 'requested' && 'text-warning')}
        >
            {VOID_TEXT[state]}
        </Badge>
    );
}
