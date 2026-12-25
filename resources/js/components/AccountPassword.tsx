import Field from '@/components/Field';

/** The password of a meter account, as the Tapo app has it. */
export default function AccountPassword({
    id,
    ...field
}: {
    id: string;
    error?: string;
    autoFocus?: boolean;
}) {
    return (
        <Field
            {...field}
            id={id}
            name="password"
            type="password"
            autoComplete="off"
            label="Password"
            hint="The one set in the Tapo app for this account. It is kept sealed and never shown."
        />
    );
}
