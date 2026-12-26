import Field from '@/components/Field';
import { OverlayForm } from '@/components/OverlayForm';
import { PASSWORDS } from '@/components/PasswordForm';
import { counted } from '@/lib/labels';
import { modelText, namesOn } from '@/lib/meters';
import { accountPasswords, meterPasswords } from '@/lib/routes';
import type { Account, Machine, MeterRow } from '@/types';

/** What the form for a new password of a meter, or of the account that opens it, is called. */
export const passwordTitle = (meter: MeterRow, account?: Account) =>
    `New password for ${account ? account.username : modelText(meter)}`;

/** A new password for a meter: its account's, with the meters it counts for, or its own. */
export default function MeterPassword({
    meter,
    account,
    meters,
    machines,
    onDone,
}: {
    meter: MeterRow;
    account?: Account;
    meters: MeterRow[];
    machines: Machine[];
    onDone: () => void;
}) {
    const opened = meters.filter((m) => account && m.account_id === account.id);

    return (
        <OverlayForm
            form={
                account
                    ? accountPasswords.update.form(account.id)
                    : meterPasswords.update.form(meter.id)
            }
            save="Save the password"
            saving="Saving…"
            passwords={PASSWORDS}
            onSaved={onDone}
            back={{ label: 'Back', onClick: onDone }}
        >
            {({ errors }) => (
                <>
                    <p className="wrap-anywhere">
                        {account
                            ? opensText('This account opens', opened, machines)
                            : `The one you set in ${meter.app}. It is for this meter only.`}
                    </p>
                    <Field
                        id="meter-password"
                        name="password"
                        type="password"
                        autoComplete="off"
                        autoFocus
                        label="Password"
                        hint="It is kept sealed and never shown."
                        error={errors.password}
                    />
                </>
            )}
        </OverlayForm>
    );
}

/** "This account opens 6 meters: Washer 1, Washer 2." */
export function opensText(
    start: string,
    meters: MeterRow[],
    machines: Machine[],
    one = 'meter',
): string {
    const names = namesOn(meters, machines).join(', ');

    return `${start} ${counted(meters.length, one)}${names && `: ${names}`}.`;
}
