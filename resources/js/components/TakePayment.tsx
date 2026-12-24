import { useState } from 'react';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';
import PaymentChoice, { CASH } from '@/components/PaymentChoice';
import { Button } from '@/components/ui/button';
import { orderText } from '@/lib/queue';
import { laterPayments } from '@/lib/routes';
import { newKey } from '@/lib/submitKey';
import { intoShift } from '@/lib/till';
import type { OrderRow, Till } from '@/types';

type Paid = Pick<OrderRow, 'id' | 'number' | 'name' | 'owed'>;

/** Takes the whole amount of an order that is not paid, and may release it in one go (014 US8). */
export default function TakePayment({
    order,
    till: { open_shift, methods },
    release = false,
}: {
    order: Paid;
    till: Till;
    release?: boolean;
}) {
    const [payBy, setPayBy] = useState(CASH);
    const [reference, setReference] = useState('');
    const [submitKey] = useState(newKey);
    // It stays on screen for a moment after the page says that the order is paid.
    const [owed] = useState(order.owed);
    const method = methods.find((m) => m.id === payBy);
    const take = `Take ${owed?.text}`;

    return (
        <OverlayForm
            form={{
                ...laterPayments.store.form(order.id),
                transform: () => ({
                    shift_id: open_shift?.id ?? null,
                    submit_key: submitKey,
                    payment: method ? 'method' : CASH,
                    version_id: method?.version_id ?? null,
                    reference: method?.asks_reference ? reference : null,
                    release,
                }),
            }}
            save={release ? `${take} and release` : take}
            saving="Saving…"
            unchanged={payBy !== CASH && !method}
        >
            {({ errors }) => (
                <>
                    <div>
                        <p className="wrap-anywhere text-muted-foreground">
                            {orderText(order)}
                        </p>
                        <p className="text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums">
                            {owed?.text}
                        </p>
                        <p className="mt-1 text-muted-foreground">
                            {intoShift(open_shift)}
                        </p>
                    </div>
                    <PaymentChoice
                        methods={methods}
                        payBy={payBy}
                        onPayBy={setPayBy}
                        reference={reference}
                        onReference={setReference}
                        totalMinor={owed?.minor ?? 0}
                        errors={errors}
                    />
                </>
            )}
        </OverlayForm>
    );
}

/** The way to it from a page about the order. */
export function TakePaymentButton({
    order,
    till,
}: {
    order: Paid;
    till: Till;
}) {
    const [open, setOpen] = useState(false);

    return (
        <>
            <Button
                variant="outline"
                size="sm"
                aria-label={`Take payment, order ${order.number}`}
                onClick={() => setOpen(true)}
            >
                Take payment
            </Button>
            {open && (
                <FormOverlay
                    title="Take payment"
                    onClose={() => setOpen(false)}
                >
                    <TakePayment order={order} till={till} />
                </FormOverlay>
            )}
        </>
    );
}
