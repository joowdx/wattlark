import FormError from '@/components/FormError';
import NotReached from '@/components/NotReached';
import { Button } from '@/components/ui/button';
import { useMarkStep } from '@/hooks/useMarkStep';
import { isReady, leftOf } from '@/lib/orderThings';
import { inStep, markOf, nextStep } from '@/lib/queueParts';
import type { OrderRow as Order, Queue, StepSent } from '@/types';

/** What the opened order starts with: its release, or which things of a step go on. */
export type StartWith = 'release' | { queue: Queue; step: string };

type Next = { text: string } & ({ step: StepSent } | { opens: StartWith });

function nextOf(order: Order, queue: Queue, step: string): Next {
    const next = nextStep(queue, step);
    const here = inStep(order, queue, step);

    if (next) {
        return here.length > 1
            ? { text: next.text, opens: { queue, step } }
            : { text: next.text, step: markOf(queue, step, next, here) };
    }

    return leftOf(order).every(isReady) && !order.owed
        ? { text: 'Release', step: { step: 'released' } }
        : { text: 'Release', opens: 'release' };
}

/** The one button of an order in a step of a queue; with several things there it asks which (AS3-2, AS3-5). */
export default function StepButton({
    order,
    queue,
    step,
    onOpen,
}: {
    order: Order;
    queue: Queue;
    step: string;
    onOpen: (startWith: StartWith) => void;
}) {
    const { mark, errors, unreached, sending } = useMarkStep(order.id);
    const next = nextOf(order, queue, step);

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                size="sm"
                className="h-auto min-h-11 max-w-full whitespace-normal"
                disabled={sending}
                aria-label={`${next.text}, order ${order.number}`}
                onClick={() =>
                    'step' in next
                        ? mark([next.step], order.last_entry)
                        : onOpen(next.opens)
                }
            >
                {next.text}
            </Button>
            <FormError errors={errors} />
            {unreached && <NotReached />}
        </div>
    );
}
