import StageSign from '@/components/StageSign';
import StepSign from '@/components/StepSign';
import { stageText } from '@/lib/queue';
import { partName, partSign, partsOf, partStep } from '@/lib/queueParts';
import type { OrderRow, Queue } from '@/types';

/** Where an order is; one with several parts says it of each (021 AS4-3). */
export default function OrderStages({
    order,
    queues,
}: {
    order: OrderRow;
    queues: Queue[];
}) {
    const parts = partsOf(order);

    if (parts.length === 0 || order.released) {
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
            className="flex items-center gap-2 wrap-anywhere text-muted-foreground"
        >
            <StepSign sign={partSign(order, part, queues)} />
            {parts.length > 1 && `${partName(part, queues)}: `}
            {partStep(order, part, queues)}
        </span>
    ));
}
