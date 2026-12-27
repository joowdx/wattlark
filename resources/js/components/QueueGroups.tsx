import OrderRow from '@/components/OrderRow';
import StepButton from '@/components/StepButton';
import type { StartWith } from '@/components/StepButton';
import StepSign from '@/components/StepSign';
import { LAUNDRY } from '@/lib/orderThings';
import { mainPart, queueGroups, shownOf, stepGroups } from '@/lib/queueParts';
import type { Part } from '@/lib/queueParts';
import type { OrderRow as Order, Queue, QueueMachine } from '@/types';

/** The orders by step: beside each other in a wide window, under each other in a narrow one. */
export default function QueueGroups({
    orders,
    queues,
    part,
    saysParts,
    machines,
    now,
    tz,
    onOpen,
}: {
    orders: Order[];
    queues: Queue[];
    /** The part whose steps these are; without it an order is under its own stage. */
    part?: Part;
    saysParts?: boolean;
    machines: QueueMachine[];
    now: number;
    tz: string;
    onOpen: (order: Order, startWith?: StartWith) => void;
}) {
    const queue = queues.find(({ id }) => id === part);
    const groups = queue
        ? stepGroups(orders, queue)
        : queueGroups(orders, part ? LAUNDRY : undefined);

    return (
        <div className="grid grid-cols-[repeat(auto-fit,minmax(min(17rem,100%),1fr))] items-start gap-x-5 gap-y-8">
            {groups.map(({ id, name, sign, orders: inStep }) => (
                <section
                    key={id}
                    data-stage={id}
                    aria-labelledby={`stage-${id}`}
                    className="flex flex-col gap-3"
                >
                    <h2
                        id={`stage-${id}`}
                        className="flex items-center gap-3 text-xl leading-tight font-bold tracking-[-.03em]"
                    >
                        <StepSign sign={sign} />
                        <span className="wrap-anywhere">
                            {name}{' '}
                            <span className="text-muted-foreground tabular-nums">
                                {inStep.length}
                            </span>
                        </span>
                    </h2>
                    <ul className="flex flex-col gap-2">
                        {inStep.map((order) => {
                            const of = part ?? mainPart(order, queues);

                            return (
                                <li key={order.id}>
                                    <OrderRow
                                        order={order}
                                        part={of}
                                        queues={queues}
                                        here={shownOf(
                                            order,
                                            of,
                                            queues,
                                            queue && id,
                                        )}
                                        saysParts={saysParts}
                                        action={
                                            queue && (
                                                <StepButton
                                                    order={order}
                                                    queue={queue}
                                                    step={id}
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
                            );
                        })}
                    </ul>
                </section>
            ))}
        </div>
    );
}
