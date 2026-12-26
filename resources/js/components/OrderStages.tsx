import StageSign from '@/components/StageSign';
import { PARTS, partsOf, stageText } from '@/lib/queue';
import type { OrderRow } from '@/types';

/** Where an order is; one with laundry and services says it of each (021 AS4-3). */
export default function OrderStages({ order }: { order: OrderRow }) {
    const parts = partsOf(order);

    if (parts.length < 2 || order.released) {
        return (
            <span className="flex items-center gap-2 text-muted-foreground">
                <StageSign stage={order.stage} />
                {stageText(order.stage)}
            </span>
        );
    }

    return parts.map((part) => (
        <span
            key={part}
            className="flex items-center gap-2 text-muted-foreground"
        >
            <StageSign stage={order[part]!.stage} />
            {PARTS[part]}: {stageText(order[part]!.stage).toLowerCase()}
        </span>
    ));
}
