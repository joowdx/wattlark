import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import LateTimes from '@/components/LateTimes';
import { OverlayForm } from '@/components/OverlayForm';
import { Button } from '@/components/ui/button';
import { FieldDescription } from '@/components/ui/field';
import { VOID_OUTCOMES, withDevice } from '@/lib/labels';
import { voidRequests } from '@/lib/routes';
import { moneyText } from '@/lib/money';
import type { Sale, SharedProps, VoidInfo } from '@/types';

/** Who asked for the sale's latest void and why, and the owner's answer (003 AS3-1 to AS3-3). */
export function VoidNote({
    info,
    asked = 'asked to void it',
}: {
    info: VoidInfo;
    asked?: string;
}) {
    const decision = info.decision;

    return (
        <div className="text-sm text-muted-foreground">
            <p>
                {withDevice(info.requested_by, info.device)} {asked}: “
                {info.reason}”
            </p>
            <LateTimes
                verb="Asked"
                ms={info.requested_ms}
                arrivedMs={info.arrived_ms}
                certain={info.time_certain}
            />
            {decision && (
                <p>
                    {VOID_OUTCOMES[decision.outcome]} by {decision.by}
                    {decision.note && `: “${decision.note}”`}
                    {decision.outcome === 'approve' &&
                        info.after_close &&
                        ', after the shift closed'}
                </p>
            )}
        </div>
    );
}

/** Asking for a void, with the reason the owner will read; the owner's own request voids at once. */
export function RequestVoid({ sale, owner }: { sale: Sale; owner: boolean }) {
    const [open, setOpen] = useState(false);
    const currency = usePage<SharedProps>().props.currentShop?.currency;
    const later = (sale.order_additions ?? []).filter((a) => !a.voided);
    const laterMinor = later.reduce((sum, a) => sum + a.total.minor, 0);
    const label = owner ? 'Void sale' : 'Request void';

    return (
        <>
            <Button
                variant="outline"
                size="sm"
                className="self-start"
                onClick={() => setOpen(true)}
            >
                {label}
            </Button>
            {open && (
                <FormOverlay title={label} onClose={() => setOpen(false)}>
                    <OverlayForm
                        form={voidRequests.store.form(sale.id)}
                        save={owner ? 'Void sale' : 'Send request'}
                        saving={owner ? 'Voiding…' : 'Sending…'}
                        destructive={owner}
                    >
                        {({ errors }) => (
                            <>
                                <FieldDescription>
                                    {owner
                                        ? 'The sale leaves the totals once you void it.'
                                        : 'The owner reads this before answering.'}
                                    {later.length > 0 &&
                                        ` This also voids what was added later: ${moneyText(laterMinor, currency ?? 'PHP')}.`}
                                </FieldDescription>
                                <Field
                                    id={`void-reason-${sale.id}`}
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
