import { router } from '@inertiajs/react';
import { useState } from 'react';
import CodeReader from '@/components/CodeReader';
import ConfirmButton from '@/components/ConfirmButton';
import FormOverlay from '@/components/FormOverlay';
import MethodFields, { FullNameField } from '@/components/MethodFields';
import { OverlayForm } from '@/components/OverlayForm';
import { Button } from '@/components/ui/button';
import { FieldDescription } from '@/components/ui/field';
import { paymentMethods } from '@/lib/routes';
import type { PaymentMethodRow } from '@/types';

type Form = 'edit' | 'code';

/**
 * What the owner can change on a payment method (015 US5): its name, its number or code,
 * whether it is offered. One that was never used can be deleted (US9). A form opens over the page.
 */
export default function MethodChanges({
    shopId,
    method,
    onTry,
}: {
    shopId: string;
    method: PaymentMethodRow;
    onTry: () => void;
}) {
    const [open, setOpen] = useState<Form | null>(null);
    const [refusal, setRefusal] = useState<string>();
    const clear = () => setRefusal(undefined);
    const start = (form: Form) => {
        clear();
        setOpen(form);
    };
    const close = () => setOpen(null);

    return (
        <>
            <div className="flex flex-wrap gap-2">
                <Button variant="outline" onClick={() => start('edit')}>
                    Edit
                </Button>
                <Button variant="outline" onClick={() => start('code')}>
                    {method.code ? 'New code' : 'Add a code'}
                </Button>
                {method.code && (
                    <Button variant="outline" onClick={onTry}>
                        Try the code
                    </Button>
                )}
                <OnOff method={method} onSent={clear} />
                {method.can_delete && (
                    <DeleteMethod method={method} onRefused={setRefusal} />
                )}
            </div>
            {refusal && (
                <p role="alert" className="text-sm text-destructive">
                    {refusal}
                </p>
            )}
            {open === 'edit' && <EditMethod method={method} onClose={close} />}
            {open === 'code' && (
                <CodeReader
                    shopId={shopId}
                    method={method}
                    onClose={close}
                    onSaved={(tried) => {
                        close();

                        if (tried) {
                            onTry();
                        }
                    }}
                />
            )}
        </>
    );
}

function EditMethod({
    method,
    onClose,
}: {
    method: PaymentMethodRow;
    onClose: () => void;
}) {
    const id = `method-${method.id}`;

    return (
        <FormOverlay title={`Edit ${method.name}`} onClose={onClose}>
            <OverlayForm
                form={paymentMethods.update.form(method.id)}
                save="Save"
                saving="Saving…"
            >
                {({ errors }) => (
                    <>
                        <MethodFields
                            id={id}
                            name={method.name}
                            number={method.number}
                            asksReference={method.asks_reference}
                            errors={errors}
                        />
                        {method.code && (
                            <FullNameField
                                id={id}
                                inCode={method.code.account_name}
                                fullName={method.code.full_name}
                                errors={errors}
                            />
                        )}
                        <FieldDescription>
                            A change applies to sales from then on; past sales
                            keep what they were made with.
                        </FieldDescription>
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}

function OnOff({
    method,
    onSent,
}: {
    method: PaymentMethodRow;
    onSent: () => void;
}) {
    const [busy, setBusy] = useState(false);
    const setActive = (active: '1' | '0') => {
        onSent();
        router.patch(
            paymentMethods.update.url(method.id),
            { active },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
            },
        );
    };

    if (!method.active) {
        return (
            <Button
                disabled={busy}
                aria-busy={busy || undefined}
                onClick={() => setActive('1')}
            >
                {busy ? 'Turning on…' : 'Turn on'}
            </Button>
        );
    }

    return (
        <ConfirmButton
            title={`Turn off ${method.name}?`}
            description="The counter and the tablets stop offering it. Past sales keep it, and you can turn it on again."
            confirmLabel="Turn off"
            busyLabel="Turning off…"
            processing={busy}
            variant="outline"
            onConfirm={() => setActive('0')}
        >
            Turn off
        </ConfirmButton>
    );
}

function DeleteMethod({
    method,
    onRefused,
}: {
    method: PaymentMethodRow;
    /** Shown by the parent: this button is gone once the method was used. */
    onRefused: (why: string) => void;
}) {
    const [busy, setBusy] = useState(false);
    const send = () =>
        router.delete(paymentMethods.destroy.url(method.id), {
            preserveScroll: true,
            onStart: () => setBusy(true),
            onFinish: () => setBusy(false),
            onError: (errors) =>
                onRefused(errors.payment_method ?? errors._form),
        });

    return (
        <ConfirmButton
            title={`Delete ${method.name}?`}
            description="It was never used. This cannot be undone."
            confirmLabel="Delete"
            busyLabel="Deleting…"
            processing={busy}
            variant="outline"
            onConfirm={send}
        >
            Delete
        </ConfirmButton>
    );
}
