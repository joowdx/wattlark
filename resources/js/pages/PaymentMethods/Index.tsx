import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';
import CodeReader from '@/components/CodeReader';
import CodeTrial from '@/components/CodeTrial';
import FormError from '@/components/FormError';
import Initial from '@/components/Initial';
import MethodChanges from '@/components/MethodChanges';
import MethodFields from '@/components/MethodFields';
import PageHeader from '@/components/PageHeader';
import Row from '@/components/Row';
import SectionHeading from '@/components/SectionHeading';
import SetupTabs from '@/components/SetupTabs';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { accountText, paidBy } from '@/lib/labels';
import { PANEL } from '@/lib/look';
import { paymentMethods as routes } from '@/lib/routes';
import { dayText, zone } from '@/lib/time';
import { cn } from '@/lib/utils';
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
            <PageHeader label="Setup" title="Payment methods">
                <p>How customers can pay.</p>
                <p className="mt-1 text-sm">
                    A change applies to sales from then on; past sales keep what
                    they were made with.
                </p>
            </PageHeader>
            <SetupTabs shopId={shop.id} current="payment-methods" />

            {adding === null && (
                <div className="flex flex-wrap gap-3">
                    <Button onClick={() => setAdding('code')}>
                        From a QR code
                    </Button>
                    <Button variant="outline" onClick={() => setAdding('name')}>
                        Without a code
                    </Button>
                </div>
            )}
            {adding === 'code' && (
                <div className={cn(PANEL, 'flex max-w-xl flex-col gap-5')}>
                    <SectionHeading>New payment method</SectionHeading>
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

            <ul className="flex flex-col gap-3">
                <Row picture={<MethodPicture name={CASH} />} title={CASH}>
                    Always offered
                </Row>
                {methods.map((method) => (
                    <Row
                        key={method.id}
                        id={`method-${method.id}`}
                        picture={<MethodPicture name={method.name} />}
                        title={
                            <span className="flex flex-wrap items-center gap-2">
                                {method.name}
                                {!method.active && (
                                    <Badge variant="secondary">Off</Badge>
                                )}
                            </span>
                        }
                        below={
                            <MethodChanges
                                shopId={shop.id}
                                method={method}
                                onTry={() => setTrying(method.id)}
                            />
                        }
                    >
                        <MethodDetails method={method} tz={shop.time_zone} />
                    </Row>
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

PaymentMethods.layout = {
    title: 'Payment methods',
    section: 'setup',
    tint: '#333333',
};

const CASH = paidBy(null);

const MethodPicture = ({ name }: { name: string }) => (
    <Initial name={name} className="size-16 self-start text-2xl" />
);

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
            className={cn(PANEL, 'flex max-w-xl flex-col gap-5')}
        >
            {({ processing, errors }) => (
                <>
                    <SectionHeading>New payment method</SectionHeading>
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
        <>
            <p>{method.code ? accountText(method.code) : 'No code'}</p>
            {method.code && <p>{amountText(method.code, tz)}</p>}
            <p>
                {method.asks_reference
                    ? 'Reference number needed'
                    : 'No reference number'}
            </p>
        </>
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
