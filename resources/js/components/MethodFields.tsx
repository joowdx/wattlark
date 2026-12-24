import Choice from '@/components/Choice';
import Field from '@/components/Field';
import type { FormErrors } from '@/components/FormError';

/**
 * What a payment method is called, the number of its account when it has no code, and whether its
 * sales need a reference number (015 US6).
 */
export default function MethodFields({
    id,
    name,
    number,
    asksReference = true,
    errors,
}: {
    id: string;
    name?: string;
    /** Null for a method with a code. */
    number: string | null;
    asksReference?: boolean;
    errors: FormErrors;
}) {
    return (
        <>
            <Field
                id={`${id}-name`}
                name="name"
                label="Name"
                hint="As the counter shows it, like Card or BPI."
                defaultValue={name}
                autoComplete="off"
                required
                error={errors.name}
            />
            {number !== null && (
                <Field
                    id={`${id}-number`}
                    name="number"
                    label="Number"
                    hint="This number is not checked with any bank. Compare it with your account."
                    defaultValue={number}
                    autoComplete="off"
                    maxLength={60}
                    required
                    error={errors.number}
                />
            )}
            <Field
                id={`${id}-reference`}
                label="Reference number"
                error={errors.asks_reference}
            >
                <Choice
                    id={`${id}-reference`}
                    name="asks_reference"
                    defaultValue={asksReference ? '1' : '0'}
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

/** The account's full name, by which the customer checks whom they pay. */
export function FullNameField({
    id,
    inCode,
    fullName,
    errors,
}: {
    id: string;
    /** The name that the code itself has. */
    inCode: string | null;
    fullName?: string | null;
    errors: FormErrors;
}) {
    return (
        <Field
            id={`${id}-full-name`}
            name="full_name"
            label="Full name"
            hint={
                inCode
                    ? 'Optional. The customer sees it below the name in the code.'
                    : 'The code has no name in it. The customer checks the account by this one.'
            }
            defaultValue={fullName ?? ''}
            autoComplete="off"
            maxLength={60}
            required={!inCode}
            error={errors.full_name}
        />
    );
}
