import { useState } from 'react';
import type { ReactNode } from 'react';
import AccountDetails from '@/components/AccountDetails';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import MethodFields, { FullNameField } from '@/components/MethodFields';
import { OverlayForm } from '@/components/OverlayForm';
import { FieldDescription, FieldError } from '@/components/ui/field';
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

/** A method got its code: the one to try. */
type OnSaved = (methodId?: string) => void;

/**
 * From the picture of a payment code to a method (015 US1), or to the code of `method` (US5), over
 * the page. The server reads the picture and keeps nothing; what it read is confirmed here.
 */
export default function CodeReader({
    shopId,
    method,
    onClose,
    onSaved,
}: {
    shopId: string;
    method?: PaymentMethodRow;
    onClose: () => void;
    onSaved: OnSaved;
}) {
    const [reading, setReading] = useState<CodeReading>();

    return (
        <FormOverlay title={titleFor(method)} onClose={onClose}>
            {!reading ? (
                <PictureForm
                    shopId={shopId}
                    methodId={method?.id}
                    onRead={setReading}
                />
            ) : method ? (
                <MethodCodeForm
                    method={method}
                    reading={reading}
                    onSaved={onSaved}
                />
            ) : (
                <NewMethodForm
                    shopId={shopId}
                    reading={reading}
                    onSaved={onSaved}
                />
            )}
        </FormOverlay>
    );
}

function titleFor(method?: PaymentMethodRow): string {
    if (!method) {
        return 'Add payment method';
    }

    return method.code
        ? `New code for ${method.name}`
        : `Add a code to ${method.name}`;
}

function PictureForm({
    shopId,
    methodId,
    onRead,
}: {
    shopId: string;
    methodId?: string;
    onRead: (reading?: CodeReading) => void;
}) {
    return (
        <OverlayForm
            form={paymentCodeReadings.store.form(shopId)}
            save="Read the code"
            saving="Reading…"
            onSaved={({ flash }) => onRead((flash as Flash).reading)}
        >
            {({ errors }) => (
                <>
                    {methodId && (
                        <input
                            type="hidden"
                            name="method_id"
                            value={methodId}
                        />
                    )}
                    <Field
                        id={`picture-${methodId ?? 'new'}`}
                        name="picture"
                        type="file"
                        accept="image/png,image/jpeg,image/webp"
                        required
                        label="Picture of the QR code"
                        hint="A screenshot from the bank's app, or a photo of the printed code. It is not kept."
                        error={errors.picture}
                    />
                </>
            )}
        </OverlayForm>
    );
}

function NewMethodForm({
    shopId,
    reading,
    onSaved,
}: {
    shopId: string;
    reading: CodeReading;
    onSaved: OnSaved;
}) {
    return (
        <OverlayForm
            form={paymentMethods.store.form(shopId)}
            save="Add"
            saving="Adding…"
            onSaved={({ flash }) => onSaved((flash as Flash).try_code)}
        >
            {({ errors }) => (
                <>
                    <Confirmed reading={reading} error={errors.content}>
                        <AccountDetails account={reading} />
                    </Confirmed>
                    <MethodFields
                        id="new-code"
                        name={reading.bank.name ?? ''}
                        number={null}
                        errors={errors}
                    />
                    <FullNameField
                        id="new-code"
                        inCode={reading.account_name}
                        errors={errors}
                    />
                </>
            )}
        </OverlayForm>
    );
}

function MethodCodeForm({
    method,
    reading,
    onSaved,
}: {
    method: PaymentMethodRow;
    reading: CodeReading;
    onSaved: OnSaved;
}) {
    const other = reading.other_account;

    return (
        <OverlayForm
            form={paymentMethodCodes.update.form(method.id)}
            save={other ? 'Change the account' : 'Use this code'}
            saving="Saving…"
            onSaved={({ flash }) => onSaved((flash as Flash).try_code)}
        >
            {({ errors }) => (
                <>
                    <Confirmed reading={reading} error={errors.content}>
                        {other && method.code ? (
                            <TwoAccounts now={method.code} next={reading} />
                        ) : (
                            <AccountDetails account={reading} />
                        )}
                    </Confirmed>
                    <FullNameField
                        id={`new-code-${method.id}`}
                        inCode={reading.account_name}
                        fullName={other ? null : method.code?.full_name}
                        errors={errors}
                    />
                    {other && (
                        <input type="hidden" name="other_account" value="1" />
                    )}
                </>
            )}
        </OverlayForm>
    );
}

/** The account to confirm, what the checks do not say about it, and its content for the server. */
function Confirmed({
    reading,
    error,
    children,
}: {
    reading: CodeReading;
    error?: string;
    children: ReactNode;
}) {
    return (
        <>
            {children}
            <FieldDescription>
                These checks do not prove that the account is yours. Check the
                details.
            </FieldDescription>
            {reading.kind === 'personal' && (
                <FieldDescription>
                    Banks keep personal and business accounts apart and may ask
                    a shop for a business code.
                </FieldDescription>
            )}
            <FieldError className="font-semibold">{error}</FieldError>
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
                    className="flex min-w-0 flex-col gap-3 rounded-lg border p-3"
                >
                    <p className="text-sm font-medium">{title}</p>
                    <AccountDetails account={account} />
                </div>
            ))}
        </div>
    );
}
