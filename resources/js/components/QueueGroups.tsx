import OrderRow from '@/components/OrderRow';
import StageSign from '@/components/StageSign';
import ServiceButton from '@/components/ServiceButton';
import type { StartWith } from '@/components/ServiceButton';
import { mainPart, queueGroups } from '@/lib/queue';
import type { Part } from '@/lib/queue';
import type { OrderRow as Order, QueueMachine } from '@/types';

/** The orders by stage: beside each other in a wide window, under each other in a narrow one. */
export default function QueueGroups({
    orders,
    part,
    saysParts,
    machines,
    now,
    tz,
    onOpen,
}: {
    orders: Order[];
    /** The part whose stages these are; without it an order is under its own stage. */
    part?: Part;
    saysParts?: boolean;
    machines: QueueMachine[];
    now: number;
    tz: string;
    onOpen: (order: Order, startWith?: StartWith) => void;
}) {
    return (
        <div className="grid grid-cols-[repeat(auto-fit,minmax(min(17rem,100%),1fr))] items-start gap-x-5 gap-y-8">
            {queueGroups(orders, part).map(
                ({ stage, name, orders: inStage }) => (
                    <section
                        key={stage}
                        data-stage={stage}
                        aria-labelledby={`stage-${stage}`}
                        className="flex flex-col gap-3"
                    >
                        <h2
                            id={`stage-${stage}`}
                            className="flex items-center gap-3 text-xl leading-tight font-bold tracking-[-.03em]"
                        >
                            <StageSign stage={stage} />
                            <span>
                                {name}{' '}
                                <span className="text-muted-foreground tabular-nums">
                                    {inStage.length}
                                </span>
                            </span>
                        </h2>
                        <ul className="flex flex-col gap-2">
                            {inStage.map((order) => (
                                <li key={order.id}>
                                    <OrderRow
                                        order={order}
                                        part={part ?? mainPart(order)}
                                        saysParts={saysParts}
                                        action={
                                            part === 'services' && (
                                                <ServiceButton
                                                    order={order}
                                                    onOpen={(startWith) =>
                                                        onOpen(order, startWith)
                                                    }
                                                />
                                            )
                                        }
                                        machines={machines}
                                        now={now}
                                        tz={tz}
                                        onOpen={() => onOpen(order)}
                                    />
                                </li>
                            ))}
                        </ul>
                    </section>
                ),
            )}
        </div>
    );
}
