import { useState } from 'react';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';
import { Button } from '@/components/ui/button';
import { FieldDescription } from '@/components/ui/field';
import { AFTER_CHANGE } from '@/hooks/usePaymentChanges';
import { paymentUndoRequests } from '@/lib/routes';
import type { TakenPayment } from '@/types';

/** Takes a payment back, with the reason; the owner's own request undoes it at once. */
export default function UndoPayment({
    payment,
    onUndone,
}: {
    payment: TakenPayment;
    /** Given by a page that marks it itself, so its list is not loaded again. */
    onUndone?: () => void;
}) {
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
                        only={onUndone && AFTER_CHANGE}
                        onSaved={() => {
                            setOpen(false);
                            onUndone?.();
                        }}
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
