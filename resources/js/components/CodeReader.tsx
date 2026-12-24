import { Form } from '@inertiajs/react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import AccountDetails from '@/components/AccountDetails';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import MethodFields, { FullNameField } from '@/components/MethodFields';
import { Button } from '@/components/ui/button';
import {
    paymentCodeReadings,
    paymentMethodCodes,
    paymentMethods,
} from '@/lib/routes';
import type {
    CodeAccount,
    CodeReading,
    Flash,
    PaymentMethodRow,
} from '@/types';

type Props = {
    shopId: string;
    onClose: () => void;
    /** A method got its code: the one to try. */
    onSaved: (methodId?: string) => void;
};

/**
 * From the picture of a payment code to a method (015 US1), or to the code of `method` (US5). The
 * server reads the picture and keeps nothing; what it read is confirmed here.
 */
export default function CodeReader({
    method,
    ...props
}: Props & { method?: PaymentMethodRow }) {
    const [reading, setReading] = useState<CodeReading | null>(null);

    if (!reading) {
        return (
            <PictureForm
                shopId={props.shopId}
                methodId={method?.id}
                onRead={setReading}
                onClose={props.onClose}
            />
        );
    }

    return method ? (
        <MethodCodeForm {...props} method={method} reading={reading} />
    ) : (
        <NewMethodForm {...props} reading={reading} />
    );
}

function PictureForm({
    shopId,
    methodId,
    onRead,
    onClose,
}: {
    shopId: string;
    methodId?: string;
    onRead: (reading: CodeReading) => void;
    onClose: () => void;
}) {
    const id = `picture-${methodId ?? 'new'}`;

    return (
        <Form
            {...paymentCodeReadings.store.form(shopId)}
            options={{ preserveScroll: true }}
            onSuccess={({ flash }) => {
                const { reading } = flash as Flash;

                if (reading) {
                    onRead(reading);
                }
            }}
            disableWhileProcessing
            className="flex max-w-md flex-col gap-6"
        >
            {({ processing, errors }) => (
                <>
                    <FormError errors={errors} />
                    {methodId && (
                        <input
                            type="hidden"
                            name="method_id"
                            value={methodId}
                        />
                    )}
                    <Field
                        id={id}
                        name="picture"
                        type="file"
                        accept="image/png,image/jpeg,image/webp"
                        required
                        label="Picture of the QR code"
                        hint="A screenshot from the bank's app, or a photo of the printed code. It is not kept."
                        error={errors.picture}
                    />
                    <Buttons
                        processing={processing}
                        label="Read the code"
                        busy="Reading…"
                        onClose={onClose}
                    />
                </>
            )}
        </Form>
    );
}

function NewMethodForm({
    shopId,
    reading,
    onClose,
    onSaved,
}: Props & { reading: CodeReading }) {
    return (
        <Form
            {...paymentMethods.store.form(shopId)}
            onSuccess={({ flash }) => onSaved((flash as Flash).try_code)}
            disableWhileProcessing
            className="flex max-w-md flex-col gap-6"
        >
            {({ processing, errors }) => (
                <>
                    <Confirmed reading={reading} errors={errors}>
                        <AccountDetails account={reading} />
                    </Confirmed>
                    <MethodFields
                        id="new-code"
                        name={reading.bank.name ?? ''}
                        errors={errors}
                    />
                    <FullNameField
                        id="new-code"
                        inCode={reading.account_name}
                        errors={errors}
                    />
                    <Buttons
                        processing={processing}
                        label="Add"
                        busy="Adding…"
                        onClose={onClose}
                    />
                </>
            )}
        </Form>
    );
}

function MethodCodeForm({
    method,
    reading,
    onClose,
    onSaved,
}: Props & { method: PaymentMethodRow; reading: CodeReading }) {
    const other = reading.other_account;
    const id = `new-code-${method.id}`;

    return (
        <Form
            {...paymentMethodCodes.update.form(method.id)}
            options={{ preserveScroll: true }}
            onSuccess={({ flash }) => onSaved((flash as Flash).try_code)}
            disableWhileProcessing
            className="flex max-w-xl flex-col gap-6"
        >
            {({ processing, errors }) => (
                <>
                    <Confirmed reading={reading} errors={errors}>
                        {other && method.code ? (
                            <TwoAccounts now={method.code} next={reading} />
                        ) : (
                            <AccountDetails account={reading} />
                        )}
                    </Confirmed>
                    <FullNameField
                        id={id}
                        inCode={reading.account_name}
                        fullName={other ? null : method.code?.full_name}
                        errors={errors}
                    />
                    {other && (
                        <input type="hidden" name="other_account" value="1" />
                    )}
                    <Buttons
                        processing={processing}
                        label={other ? 'Change the account' : 'Use this code'}
                        busy="Saving…"
                        onClose={onClose}
                    />
                </>
            )}
        </Form>
    );
}

/** The account to confirm, what the checks do not say about it, and its content for the server. */
function Confirmed({
    reading,
    errors,
    children,
}: {
    reading: CodeReading;
    errors: Record<string, string>;
    children: ReactNode;
}) {
    return (
        <>
            <FormError errors={errors} />
            {children}
            <div className="space-y-2 text-sm text-muted-foreground">
                <p>
                    These checks do not prove that the account is yours. Check
                    the details.
                </p>
                {reading.kind === 'personal' && (
                    <p>
                        Banks keep personal and business accounts apart and may
                        ask a shop for a business code.
                    </p>
                )}
            </div>
            {errors.content && (
                <p role="alert" className="text-sm text-destructive">
                    {errors.content}
                </p>
            )}
            <input type="hidden" name="content" value={reading.content} />
        </>
    );
}

function TwoAccounts({ now, next }: { now: CodeAccount; next: CodeAccount }) {
    const sides = [
        { title: 'Account now', account: now },
        { title: 'New account', account: next },
    ];

    return (
        <div className="grid grid-cols-2 gap-4">
            {sides.map(({ title, account }) => (
                <div
                    key={title}
                    role="group"
                    aria-label={title}
                    className="min-w-0 space-y-3 rounded-lg border p-3"
                >
                    <p className="text-sm font-medium">{title}</p>
                    <AccountDetails account={account} />
                </div>
            ))}
        </div>
    );
}

function Buttons({
    processing,
    label,
    busy,
    onClose,
}: {
    processing: boolean;
    label: string;
    busy: string;
    onClose: () => void;
}) {
    return (
        <div className="flex gap-3">
            <Button
                type="submit"
                disabled={processing}
                aria-busy={processing || undefined}
            >
                {processing ? busy : label}
            </Button>
            <Button type="button" variant="outline" onClick={onClose}>
                Cancel
            </Button>
        </div>
    );
}
