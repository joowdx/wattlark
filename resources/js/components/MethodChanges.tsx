import { Form, router } from '@inertiajs/react';
import { useState } from 'react';
import CodeReader from '@/components/CodeReader';
import ConfirmButton from '@/components/ConfirmButton';
import FormError from '@/components/FormError';
import MethodFields, { FullNameField } from '@/components/MethodFields';
import { Button } from '@/components/ui/button';
import { paymentMethods } from '@/lib/routes';
import type { PaymentMethodRow } from '@/types';

/**
 * What the owner can change on a payment method (015 US5): its name, its code, whether it is
 * offered. The buttons come first; a form opens below them, over the full width of the row.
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
    const [open, setOpen] = useState<'edit' | 'code' | null>(null);
    const close = () => setOpen(null);
    const panel = `method-${method.id}-form`;
    const opens = (what: 'edit' | 'code', label: string) => (
        <Button
            variant="outline"
            size="sm"
            aria-expanded={open === what}
            aria-controls={panel}
            onClick={() => setOpen(open === what ? null : what)}
        >
            {open === what ? 'Close' : label}
        </Button>
    );

    return (
        <>
            <div className="flex flex-wrap gap-2">
                {opens('edit', 'Edit')}
                {opens('code', method.code ? 'New code' : 'Add a code')}
                {method.code && (
                    <Button variant="outline" size="sm" onClick={onTry}>
                        Try the code
                    </Button>
                )}
                <OnOff method={method} />
            </div>
            {open && (
                <div id={panel} className="w-full pt-1 pb-2">
                    {open === 'edit' ? (
                        <EditForm method={method} onSaved={close} />
                    ) : (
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
                </div>
            )}
        </>
    );
}

function EditForm({
    method,
    onSaved,
}: {
    method: PaymentMethodRow;
    onSaved: () => void;
}) {
    const id = `method-${method.id}`;

    return (
        <Form
            {...paymentMethods.update.form(method.id)}
            options={{ preserveScroll: true }}
            onSuccess={onSaved}
            disableWhileProcessing
            className="flex max-w-md flex-col gap-6"
        >
            {({ errors, processing }) => (
                <>
                    <FormError errors={errors} />
                    <MethodFields
                        id={id}
                        name={method.name}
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
                    <Button
                        type="submit"
                        className="self-start"
                        disabled={processing}
                        aria-busy={processing || undefined}
                    >
                        {processing ? 'Saving…' : 'Save'}
                    </Button>
                </>
            )}
        </Form>
    );
}

function OnOff({ method }: { method: PaymentMethodRow }) {
    const [busy, setBusy] = useState(false);
    const setActive = (active: '1' | '0') =>
        router.patch(
            paymentMethods.update.url(method.id),
            { active },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
            },
        );

    if (!method.active) {
        return (
            <Button
                size="sm"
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
            size="sm"
            onConfirm={() => setActive('0')}
        >
            Turn off
        </ConfirmButton>
    );
}
