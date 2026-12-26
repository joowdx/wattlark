import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import type { FormErrors } from '@/components/FormError';
import MachineSelect from '@/components/MachineSelect';
import { opensText } from '@/components/MeterPassword';
import { OverlayForm } from '@/components/OverlayForm';
import { PASSWORDS } from '@/components/PasswordForm';
import { moveQuestion } from '@/lib/meters';
import { meters as routes } from '@/lib/routes';
import type { Account, FoundMeter, Machine, MeterRow } from '@/types';

/** The second part of Add meter: only what the chosen meter needs, and its machine. */
export default function MeterSignIn({
    shopId,
    found,
    accounts,
    meters,
    machines,
    onAdded,
    onBack,
}: {
    shopId: string;
    found: FoundMeter;
    /** The shop's accounts of its maker. */
    accounts: Account[];
    meters: MeterRow[];
    machines: Machine[];
    onAdded: () => void;
    onBack: () => void;
}) {
    const [accountId, setAccountId] = useState(accounts[0]?.id ?? '');
    const [machineId, setMachineId] = useState('');
    /** The account whose saved password the meter refused. */
    const [refused, setRefused] = useState<string>();
    /** The account of the last refusal, empty for a new one: its errors are not another's. */
    const [answered, setAnswered] = useState<string>();
    const account =
        found.sign_in === 'account'
            ? accounts.find((a) => a.id === accountId)
            : undefined;
    const ask = moveQuestion(
        meters,
        machines.filter((m) => m.id === machineId),
    );

    return (
        <OverlayForm
            form={{
                ...routes.store.form(shopId),
                transform: ({ username, password }) => ({
                    mac: found.mac,
                    ip: found.ip,
                    ...(account && { account_id: account.id }),
                    ...(username !== undefined && { username }),
                    ...(password !== undefined && { password }),
                    ...(machineId && { machine_id: machineId }),
                    move: ask !== undefined,
                }),
            }}
            save="Add"
            saving="Adding…"
            passwords={PASSWORDS}
            ask={ask}
            onSaved={onAdded}
            onRefused={({ _code }) => {
                setAnswered(account?.id ?? '');

                if (account && _code === 'password_refused') {
                    setRefused(account.id);
                }
            }}
            back={{ label: 'Back', onClick: onBack }}
        >
            {({ errors }) => (
                <>
                    {found.model === null && (
                        <p>The model is shown after signing in.</p>
                    )}
                    {found.sign_in === 'none' && <p>No sign-in needed</p>}
                    {found.sign_in === 'account' && accounts.length > 0 && (
                        <Field
                            id="meter-account"
                            label="Account"
                            error={errors.account_id}
                        >
                            <Choice
                                id="meter-account"
                                name="account_id"
                                value={account?.id ?? ''}
                                onValueChange={setAccountId}
                                aria-invalid={
                                    errors.account_id ? true : undefined
                                }
                                aria-describedby={
                                    errors.account_id
                                        ? 'meter-account-error'
                                        : undefined
                                }
                                options={[
                                    ...accounts.map((a) => ({
                                        value: a.id,
                                        label: a.username,
                                    })),
                                    { value: '', label: 'Another account' },
                                ]}
                            />
                        </Field>
                    )}
                    {found.sign_in === 'account' && !account && (
                        <NewAccount
                            app={found.app}
                            errors={answered === '' ? errors : {}}
                        />
                    )}
                    {account && refused === account.id && (
                        <Password
                            error={
                                answered === account.id
                                    ? errors.password
                                    : undefined
                            }
                            hint={countsFor(
                                meters.filter(
                                    (m) => m.account_id === account.id,
                                ),
                                machines,
                            )}
                        />
                    )}
                    {found.sign_in === 'password' && (
                        <Password
                            error={errors.password}
                            hint={`The one you set in ${found.app}.`}
                        />
                    )}
                    {found.channels === 1 && (
                        <MachineSelect
                            id="meter-machine"
                            none="No machine yet"
                            machines={machines}
                            meters={meters}
                            value={machineId}
                            onValueChange={setMachineId}
                            error={errors.machine_id}
                        />
                    )}
                </>
            )}
        </OverlayForm>
    );
}

function NewAccount({ app, errors }: { app: string; errors: FormErrors }) {
    return (
        <>
            <Field
                id="meter-login"
                name="username"
                label="Login"
                hint={`Those of ${app}.`}
                autoComplete="off"
                error={errors.username}
            />
            <Password
                error={errors.password}
                hint="It is kept sealed and never shown."
            />
        </>
    );
}

function Password({ hint, error }: { hint?: string; error?: string }) {
    return (
        <Field
            id="meter-password"
            name="password"
            type="password"
            autoComplete="off"
            label="Password"
            hint={hint}
            error={error}
        />
    );
}

/** What else a new password of a saved account counts for. */
const countsFor = (others: MeterRow[], machines: Machine[]) =>
    others.length > 0
        ? opensText('It also counts for', others, machines, 'other meter')
        : undefined;
