import { useState } from 'react';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';
import PaymentChoice, { CASH } from '@/components/PaymentChoice';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useSubmitKey } from '@/hooks/useSubmitKey';
import { orderText } from '@/lib/queue';
import { isSomeOut } from '@/lib/queueParts';
import { laterPayments } from '@/lib/routes';
import { intoShift, otherShifts } from '@/lib/till';
import type { OrderRow, Till } from '@/types';

type Paid = Pick<
    OrderRow,
    'id' | 'number' | 'name' | 'owed' | 'released' | 'releases'
>;

/** Takes the whole amount owed for an order, for all its sales, and may release it in one go (014 US8, 024 AS8-6). */
export default function TakePayment({
    order,
    till: { open_shift, methods },
    release = false,
    onSaved,
}: {
    order: Paid;
    till: Till;
    release?: boolean;
    /** Goes on in the overlay, which else closes. */
    onSaved?: () => void;
}) {
    const [payBy, setPayBy] = useState(CASH);
    const [reference, setReference] = useState('');
    const keyOf = useSubmitKey();
    // It stays on screen for a moment after the page says that the order is paid.
    const [owed] = useState(order.owed);
    const method = methods.find((m) => m.id === payBy);
    const take = `Take ${owed?.text}`;

    return (
        <OverlayForm
            form={{
                ...laterPayments.store.form(order.id),
                transform: () => {
                    const payment = {
                        shift_id: open_shift?.id ?? null,
                        amount_minor: owed?.minor ?? 0,
                        payment: method ? 'method' : CASH,
                        version_id: method?.version_id ?? null,
                        reference: method?.asks_reference ? reference : null,
                        release,
                    };

                    return { ...payment, submit_key: keyOf(payment) };
                },
            }}
            save={release ? `${take} and release` : take}
            saving="Saving…"
            onSaved={onSaved}
            unchanged={payBy !== CASH && !method}
        >
            {({ errors }) => (
                <>
                    <div>
                        <p className="wrap-anywhere text-muted-foreground">
                            {orderText(order)}
                        </p>
                        {isSomeOut(order) && (
                            <Badge variant="outline" className="mt-1">
                                Some released
                            </Badge>
                        )}
                        <p className="mt-2 text-sm text-muted-foreground">
                            Owed
                        </p>
                        <p className="text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums">
                            {owed?.text}
                        </p>
                        <p className="mt-1 text-muted-foreground">
                            {intoShift(open_shift)} {otherShifts(open_shift)}
                        </p>
                    </div>
                    {/* The overlay asks before a choice is thrown away. */}
                    <input type="hidden" name="payment" value={payBy} />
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
