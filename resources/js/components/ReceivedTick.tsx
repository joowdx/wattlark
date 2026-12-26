import type { ComponentProps } from 'react';
import { Checkbox } from '@/components/ui/checkbox';
import type { PaymentChanges } from '@/hooks/usePaymentChanges';
import type { TakenPayment } from '@/types';

/** Whether the owner saw the money in the account (026 US3). */
export default function ReceivedTick({
    payment,
    changes,
    ...checkbox
}: {
    payment: TakenPayment;
    changes: PaymentChanges;
} & Pick<ComponentProps<typeof Checkbox>, 'id' | 'aria-label' | 'className'>) {
    return (
        <Checkbox
            {...checkbox}
            checked={payment.received !== null}
            onCheckedChange={(on) => changes.tick(payment, on === true)}
        />
    );
}

/** Said beside the tick that went back to what it was. */
export function TickFailed({
    payment,
    changes,
}: {
    payment: TakenPayment;
    changes: PaymentChanges;
}) {
    return (
        changes.failed === payment.id && (
            <span role="alert" className="text-sm text-destructive">
                This was not saved. Try again.
            </span>
        )
    );
}
