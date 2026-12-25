import FormError from '@/components/FormError';
import NotReached from '@/components/NotReached';
import { Button } from '@/components/ui/button';
import { useMarkStep } from '@/hooks/useMarkStep';
import type { OrderRow as Order, StepSent } from '@/types';

/** What the opened order starts with. */
export type StartWith = 'release' | 'pay';

type Next = { text: string } & ({ step: StepSent } | { opens: StartWith });

/** The next step of the services of an order; a release that asks something opens the order. */
function nextOf(order: Order): Next | null {
    switch (order.services?.stage) {
        case 'to_do':
            return { text: 'Start', step: { step: 'started' } };
        case 'in_progress':
            return { text: 'Done', step: { step: 'finished' } };
        case 'ready':
            if (order.stage !== 'ready') {
                return { text: 'Release now', opens: 'release' };
            }

            return order.owed
                ? { text: 'Release', opens: 'pay' }
                : { text: 'Release', step: { step: 'released' } };
        default:
            return null;
    }
}

/** The one button of an order under Services, done at once (021 AS4-2). */
export default function ServiceButton({
    order,
    onOpen,
}: {
    order: Order;
    onOpen: (startWith: StartWith) => void;
}) {
    const { mark, errors, unreached, sending } = useMarkStep(order.id);
    const next = nextOf(order);

    if (!next) {
        return null;
    }

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                size="sm"
                variant={next.text === 'Release now' ? 'outline' : 'default'}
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
