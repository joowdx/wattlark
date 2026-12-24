import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import SetupNav from '@/components/SetupNav';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { paymentMethods as routes } from '@/lib/routes';
import type { PaymentMethodRow, SharedProps } from '@/types';

/** How customers can pay (015 US6). A change applies to new sales only. */
export default function PaymentMethods({
    methods,
}: {
    methods: PaymentMethodRow[];
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const [adding, setAdding] = useState(false);

    return (
        <>
            <SetupNav shopId={shop.id} current="payment-methods" />

            <div className="max-w-2xl space-y-4">
                <Heading
                    title="Payment methods"
                    description="How customers can pay. A change applies to sales from then on; past sales keep what they were made with."
                />
                {adding ? (
                    <AddMethod
                        shopId={shop.id}
                        onClose={() => setAdding(false)}
                    />
                ) : (
                    <Button onClick={() => setAdding(true)}>
                        Without a code
                    </Button>
                )}
            </div>

            <ul className="max-w-2xl divide-y overflow-hidden rounded-xl border bg-card shadow-xs">
                <li className="space-y-1 px-4 py-3">
                    <h2 className="text-sm font-medium">Cash</h2>
                    <p className="text-sm text-muted-foreground">
                        Always offered
                    </p>
                </li>
                {methods.map((method) => (
                    <MethodRow key={method.id} method={method} />
                ))}
            </ul>
        </>
    );
}

PaymentMethods.layout = { title: 'Payment methods', section: 'setup' };

function AddMethod({
    shopId,
    onClose,
}: {
    shopId: string;
    onClose: () => void;
}) {
    return (
        <Form
            {...routes.store.form(shopId)}
            onSuccess={onClose}
            disableWhileProcessing
            className="flex max-w-md flex-col gap-6 rounded-xl border p-4"
        >
            {({ processing, errors }) => (
                <>
                    <FormError errors={errors} />
                    <MethodFields id="method" errors={errors} />
                    <div className="flex gap-3">
                        <Button
                            type="submit"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Adding…' : 'Add'}
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            onClick={onClose}
                        >
                            Cancel
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}

/** What a method is called and whether its sales need a reference number. */
function MethodFields({
    id,
    method,
    errors,
}: {
    id: string;
    method?: PaymentMethodRow;
    errors: Record<string, string>;
}) {
    return (
        <>
            <Field
                id={`${id}-name`}
                name="name"
                label="Name"
                hint="As the counter shows it, like Card or BPI."
                defaultValue={method?.name}
                autoComplete="off"
                error={errors.name}
            />
            <Field
                id={`${id}-reference`}
                label="Reference number"
                error={errors.asks_reference}
            >
                <Choice
                    id={`${id}-reference`}
                    name="asks_reference"
                    defaultValue={method?.asks_reference === false ? '0' : '1'}
                    aria-invalid={errors.asks_reference ? true : undefined}
                    options={[
                        { value: '1', label: 'Needed for each sale' },
                        { value: '0', label: 'Not needed' },
                    ]}
                />
            </Field>
        </>
    );
}

function MethodRow({ method }: { method: PaymentMethodRow }) {
    const [open, setOpen] = useState(false);
    const [busy, setBusy] = useState(false);
    const id = `method-${method.id}`;
    const setActive = (active: boolean) =>
        router.patch(
            routes.update.url(method.id),
            { active: active ? '1' : '0' },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
            },
        );

    return (
        <li id={id} className="px-4 py-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="min-w-0 space-y-1">
                    <div className="flex items-center gap-2">
                        <h2 className="truncate text-sm font-medium">
                            {method.name}
                        </h2>
                        {!method.active && (
                            <Badge variant="secondary">Off</Badge>
                        )}
                    </div>
                    <p className="text-sm text-muted-foreground">
                        No code ·{' '}
                        {method.asks_reference
                            ? 'Reference number needed'
                            : 'No reference number'}
                    </p>
                </div>
                <div className="flex flex-none gap-2">
                    <Button
                        variant="outline"
                        size="sm"
                        aria-expanded={open}
                        aria-controls={`${id}-form`}
                        onClick={() => setOpen(!open)}
                    >
                        {open ? 'Close' : 'Edit'}
                    </Button>
                    {method.active ? (
                        <ConfirmButton
                            title={`Turn off ${method.name}?`}
                            description="The counter and the tablets stop offering it. Past sales keep it, and you can turn it on again."
                            confirmLabel="Turn off"
                            busyLabel="Turning off…"
                            processing={busy}
                            variant="outline"
                            onConfirm={() => setActive(false)}
                        >
                            Turn off
                        </ConfirmButton>
                    ) : (
                        <Button
                            size="sm"
                            disabled={busy}
                            aria-busy={busy || undefined}
                            onClick={() => setActive(true)}
                        >
                            {busy ? 'Turning on…' : 'Turn on'}
                        </Button>
                    )}
                </div>
            </div>
            {open && (
                <Form
                    id={`${id}-form`}
                    {...routes.update.form(method.id)}
                    options={{ preserveScroll: true }}
                    onSuccess={() => setOpen(false)}
                    disableWhileProcessing
                    className="mt-4 flex max-w-md flex-col gap-6 pb-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <FormError errors={errors} />
                            <MethodFields
                                id={id}
                                method={method}
                                errors={errors}
                            />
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
            )}
        </li>
    );
}
