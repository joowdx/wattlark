import { Button } from '@/components/ui/button';
import { isDone } from '@/lib/queue';
import type { OrderRow as Order, StepSent } from '@/types';

/** What is of the whole order: its release and its payment, and the way back from its last steps. */
export default function OrderEnd({
    order,
    disabled,
    onStep,
    onPacked,
    onRelease,
    onPay,
}: {
    order: Order;
    disabled: boolean;
    onStep: (step: StepSent) => void;
    onPacked: () => void;
    /** Asks why, for an order that is not ready or not paid. */
    onRelease: () => void;
    /** Takes what is owed, and releases it in one go. */
    onPay: (release: boolean) => void;
}) {
    const { laundry, services, owed } = order;
    const ready = order.stage === 'ready';
    const both = laundry?.undoes_next && services?.undoes_next;
    const undo = (undoes: string, text: string) => (
        <Button
            variant="outline"
            disabled={disabled}
            onClick={() => onStep({ step: 'undo', undoes })}
        >
            {text}
        </Button>
    );

    return (
        <>
            {ready && owed && (
                <Button disabled={disabled} onClick={() => onPay(true)}>
                    Take payment
                </Button>
            )}
            {ready && !owed && (
                <Button
                    disabled={disabled}
                    onClick={() => onStep({ step: 'released' })}
                >
                    {laundry ? 'Released' : 'Release'}
                </Button>
            )}
            <div className="flex flex-wrap gap-2">
                {laundry && laundry.stage !== 'ready' && !isDone(laundry) && (
                    <Button
                        variant="outline"
                        disabled={disabled}
                        onClick={onPacked}
                    >
                        Packed
                    </Button>
                )}
                {!ready && owed && (
                    <Button
                        variant="outline"
                        disabled={disabled}
                        onClick={() => onPay(false)}
                    >
                        Take payment
                    </Button>
                )}
                {laundry?.undoes_next &&
                    undo(
                        laundry.undoes_next,
                        both ? 'Undo last laundry step' : 'Undo last step',
                    )}
                {services?.undoes_next &&
                    undo(
                        services.undoes_next,
                        both ? 'Undo last service step' : 'Undo last step',
                    )}
                {(!ready || owed) && (
                    <Button
                        variant="outline"
                        disabled={disabled}
                        onClick={onRelease}
                    >
                        {ready ? 'Release without payment' : 'Release now'}
                    </Button>
                )}
            </div>
        </>
    );
}
