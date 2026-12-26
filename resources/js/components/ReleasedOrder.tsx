import { useState } from 'react';
import ReasonForm from '@/components/ReasonForm';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { momentText, soldText, undoesNext } from '@/lib/queue';
import type { OrderRow as Order, StepSent } from '@/types';

/** When a released order went and by whom, and the way back to the queue (014 AS3-5, AS3-6). */
export default function ReleasedOrder({
    order,
    released,
    now,
    tz,
    error,
    disabled,
    onStep,
    onPay,
}: {
    order: Order;
    released: NonNullable<Order['released']>;
    now: number;
    tz: string;
    error?: string;
    disabled: boolean;
    onStep: (step: StepSent) => void;
    onPay: () => void;
}) {
    const [asking, setAsking] = useState(false);
    const notDone = order.runs.filter((r) => r.state === 'not_done');
    const undoes = undoesNext(order);

    return (
        <>
            <div>
                <p>
                    Released {momentText(released.ms, now, tz)}, by{' '}
                    {released.by}.
                </p>
                {released.reason && <p>Reason: {released.reason}</p>}
                {notDone.length > 0 && <p>Not done: {soldText(notDone)}.</p>}
            </div>
            {order.owed && !asking && (
                <Button disabled={disabled} onClick={onPay}>
                    Take payment
                </Button>
            )}
            {undoes && !asking && (
                <Button
                    variant="outline"
                    className="self-start"
                    disabled={disabled}
                    onClick={() => setAsking(true)}
                >
                    Not released
                </Button>
            )}
            {undoes && asking && (
                <SheetView title="Not released">
                    <ReasonForm
                        label="Why is it back?"
                        save="Put back in the queue"
                        error={error}
                        disabled={disabled}
                        onSave={(reason) =>
                            onStep({ step: 'undo', undoes, reason })
                        }
                    >
                        <Button
                            type="button"
                            variant="outline"
                            disabled={disabled}
                            onClick={() => setAsking(false)}
                        >
                            Back
                        </Button>
                    </ReasonForm>
                </SheetView>
            )}
        </>
    );
}
