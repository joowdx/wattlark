import type { ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useLabels } from '@/lib/labels';
import ThingPicture from '@/components/ThingPicture';
import { LAUNDRY } from '@/lib/orderThings';
import { shortNames, VOID_TEXT, waitingNames } from '@/lib/queue';
import {
    isPartOut,
    otherPartsText,
    outTexts,
    partName,
    partsOf,
    rowAddOns,
    rowNames,
    spokenOrder,
    statusLines,
} from '@/lib/queueParts';
import type { RowOf } from '@/lib/queueParts';
import { cn } from '@/lib/utils';
import type { Money, OrderRow as Order, QueueMachine } from '@/types';

/** An order in the queue; pressing it opens its sheet. A screen reader gets one sentence. */
export default function OrderRow({
    order,
    part,
    queues,
    here,
    saysParts = false,
    action,
    machines,
    now,
    tz,
    onOpen,
}: RowOf & {
    /** The list has all parts, so a row says which it has. */
    saysParts?: boolean;
    /** Its next step, done from the list. */
    action?: ReactNode;
    machines: QueueMachine[];
    now: number;
    tz: string;
    onOpen: () => void;
}) {
    const row = { order, part, queues, here };
    const lines = statusLines(row, machines, useLabels(), now, tz);
    const others = otherPartsText(order, part, queues);
    const out = outTexts(order, part, queues);
    const addOns = rowAddOns(row);
    const places = saysParts
        ? partsOf(order)
              .map((p) => partName(p, queues))
              .join(' and ')
        : null;

    return (
        <div className="overflow-hidden rounded-[10px] bg-[#1c1c1c]">
            <Button
                variant="secondary"
                data-order={order.number}
                className="h-auto w-full justify-start gap-3 rounded-[10px] bg-transparent px-4 py-3 text-left font-normal whitespace-normal hover:bg-[#262626]"
                onClick={onOpen}
            >
                <span className="sr-only">
                    {spokenOrder(row, lines, [...others, ...out, places])}
                </span>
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
                        {part === LAUNDRY ? (
                            !isPartOut(order, part) && <Names order={order} />
                        ) : (
                            <span className="text-sm wrap-anywhere">
                                {rowNames(row)}
                            </span>
                        )}
                        {addOns.length > 0 && (
                            <span className="text-sm font-semibold wrap-anywhere">
                                {shortNames(addOns)}
                            </span>
                        )}
                        {lines.map(({ shown }, i) => (
                            <span
                                key={i}
                                className="text-sm text-muted-foreground"
                            >
                                {shown}
                            </span>
                        ))}
                        {others.map((other) => (
                            <span key={other} className="text-sm wrap-anywhere">
                                {other}
                            </span>
                        ))}
                        {[...out, ...(places ? [places] : [])].map((text) => (
                            <Badge
                                key={text}
                                variant="outline"
                                className="max-w-full whitespace-normal"
                            >
                                {text}
                            </Badge>
                        ))}
                        {order.owed && <OwedBadge owed={order.owed} />}
                        {order.void && <VoidBadge state={order.void} />}
                    </span>
                    {part !== LAUNDRY && <ThingPicture things={here} />}
                </span>
            </Button>
            {action && <div className="px-4 pb-3">{action}</div>}
        </div>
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
        <Badge
            variant="outline"
            className="max-w-full whitespace-normal text-warning"
        >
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
