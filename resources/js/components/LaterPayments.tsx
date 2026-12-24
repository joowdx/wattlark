import { useState } from 'react';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import LateTimes from '@/components/LateTimes';
import { OverlayForm } from '@/components/OverlayForm';
import OwnerMark from '@/components/OwnerMark';
import SaleMarks from '@/components/SaleMarks';
import { VoidNote } from '@/components/SaleVoid';
import { DayTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FieldDescription } from '@/components/ui/field';
import { paidBy, withDevice } from '@/lib/labels';
import { paymentPhotos, paymentUndoRequests } from '@/lib/routes';
import type { PaymentInfo } from '@/types';

const STATES: Partial<Record<PaymentInfo['state'], string>> = {
    double: 'Second payment, not counted',
    undone: 'Undone',
};

/** Every payment of a sale that was to be paid later, the first made first (014 US8). */
export default function LaterPayments({
    payments,
    tz,
}: {
    payments: PaymentInfo[];
    tz: string;
}) {
    return (
        payments.length > 0 && (
            <ul aria-label="Payments" className="flex flex-col gap-3">
                {payments.map((payment) => (
                    <li
                        key={payment.id}
                        className="flex flex-col items-start gap-1"
                    >
                        <PaymentLine payment={payment} tz={tz} />
                        {payment.undos.map((undo) => (
                            <VoidNote
                                key={undo.id}
                                info={undo}
                                asked="asked to undo the payment"
                            />
                        ))}
                        {payment.can_undo && <UndoPayment payment={payment} />}
                    </li>
                ))}
            </ul>
        )
    );
}

/** How much was paid, how, when and to whom. */
export function PaymentLine({
    payment,
    tz,
}: {
    payment: PaymentInfo;
    tz: string;
}) {
    const state = STATES[payment.state];

    return (
        <>
            <p className="text-foreground">
                Paid {payment.amount.text}, {paidBy(payment.method?.name)},{' '}
                <DayTime ms={payment.ts_ms} tz={tz} />
            </p>
            <p className="flex flex-wrap items-center gap-2">
                {withDevice(payment.by, payment.device)}
                {payment.by_owner && <OwnerMark />}
                {state && <Badge variant="outline">{state}</Badge>}
            </p>
            <LateTimes
                verb="Paid"
                ms={payment.ts_ms}
                arrivedMs={payment.arrived_ms}
                certain={payment.time_certain}
            />
            {payment.reference && <p>Reference {payment.reference}</p>}
            <SaleMarks sale={payment} id={payment.id} photos={paymentPhotos} />
        </>
    );
}

/** Takes a payment back, with the reason; the owner's own request undoes it at once. */
function UndoPayment({ payment }: { payment: PaymentInfo }) {
    const [open, setOpen] = useState(false);

    return (
        <>
            <Button variant="outline" size="sm" onClick={() => setOpen(true)}>
                Undo payment
            </Button>
            {open && (
                <FormOverlay
                    title="Undo payment"
                    onClose={() => setOpen(false)}
                >
                    <OverlayForm
                        form={paymentUndoRequests.store.form(payment.id)}
                        save="Undo payment"
                        saving="Undoing…"
                        destructive
                    >
                        {({ errors }) => (
                            <>
                                <FieldDescription>
                                    {payment.amount.text} leaves the money of
                                    the shift that took it.
                                </FieldDescription>
                                <Field
                                    id={`undo-reason-${payment.id}`}
                                    name="reason"
                                    label="Reason"
                                    autoComplete="off"
                                    error={errors.reason}
                                />
                            </>
                        )}
                    </OverlayForm>
                </FormOverlay>
            )}
        </>
    );
}
