import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';
import CodeReader from '@/components/CodeReader';
import CodeTrial from '@/components/CodeTrial';
import FormError from '@/components/FormError';
import Heading from '@/components/Heading';
import MethodChanges from '@/components/MethodChanges';
import MethodFields from '@/components/MethodFields';
import SetupNav from '@/components/SetupNav';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { accountText } from '@/lib/labels';
import { paymentMethods as routes } from '@/lib/routes';
import { dayText, zone } from '@/lib/time';
import type { MethodCode, PaymentMethodRow, SharedProps } from '@/types';

/** How customers can pay (015 US1, US3, US5, US6). A change applies to new sales only. */
export default function PaymentMethods({
    methods,
}: {
    methods: PaymentMethodRow[];
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const [adding, setAdding] = useState<'code' | 'name' | null>(null);
    const [trying, setTrying] = useState<string | null>(null);
    const tried = methods.find((m) => m.id === trying);
    const close = () => setAdding(null);

    return (
        <>
            <SetupNav shopId={shop.id} current="payment-methods" />

            <div className="max-w-2xl space-y-4">
                <Heading
                    title="Payment methods"
                    description="How customers can pay. A change applies to sales from then on; past sales keep what they were made with."
                />
                {adding === null && (
                    <div className="flex flex-wrap gap-3">
                        <Button onClick={() => setAdding('code')}>
                            From a QR code
                        </Button>
                        <Button
                            variant="outline"
                            onClick={() => setAdding('name')}
                        >
                            Without a code
                        </Button>
                    </div>
                )}
                {adding === 'code' && (
                    <div className="max-w-md rounded-xl border p-4">
                        <CodeReader
                            shopId={shop.id}
                            onClose={close}
                            onSaved={(id) => {
                                close();
                                setTrying(id ?? null);
                            }}
                        />
                    </div>
                )}
                {adding === 'name' && (
                    <AddMethod shopId={shop.id} onClose={close} />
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
                    <li
                        key={method.id}
                        id={`method-${method.id}`}
                        className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
                    >
                        <MethodDetails method={method} tz={shop.time_zone} />
                        <MethodChanges
                            shopId={shop.id}
                            method={method}
                            onTry={() => setTrying(method.id)}
                        />
                    </li>
                ))}
            </ul>

            {tried?.code && (
                <CodeTrial
                    methodId={tried.id}
                    name={tried.name}
                    codeId={tried.code.id}
                    onClose={() => setTrying(null)}
                />
            )}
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

function MethodDetails({
    method,
    tz,
}: {
    method: PaymentMethodRow;
    tz: string;
}) {
    return (
        <div className="min-w-0 space-y-1 text-sm text-muted-foreground">
            <div className="flex items-center gap-2 text-foreground">
                <h2 className="truncate font-medium">{method.name}</h2>
                {!method.active && <Badge variant="secondary">Off</Badge>}
            </div>
            <p>{method.code ? accountText(method.code) : 'No code'}</p>
            {method.code && <p>{amountText(method.code, tz)}</p>}
            <p>
                {method.asks_reference
                    ? 'Reference number needed'
                    : 'No reference number'}
            </p>
        </div>
    );
}

/** Who puts the amount in, by the owner's last answer. */
function amountText(code: MethodCode, tz: string): string {
    if (code.takes_amount === null || code.tried_ms === null) {
        return 'Not tried yet';
    }

    const who = code.takes_amount
        ? 'Amount is in the code'
        : 'Amount is typed by the customer';

    return `${who} · Tried ${dayText(code.tried_ms, zone(tz))}`;
}
