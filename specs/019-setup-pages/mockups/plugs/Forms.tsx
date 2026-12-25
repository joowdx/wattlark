import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import type { Account, Machine, Plug } from './data';
import { MachineField, OnlyForm } from './kit';

const SEALED = 'It is kept sealed and never shown.';

export function AddAccount({ onSave, onClose }: { onSave: (username: string) => void; onClose: () => void }) {
    return (
        <FormOverlay title="Add account" onClose={onClose}>
            <OnlyForm
                save="Add the account"
                saving="Adding…"
                send={(form) => {
                    const username = String(form.get('username') ?? '');

                    if (!username || !form.get('password')) {
                        return {
                            ...(!username && { username: 'Enter the username.' }),
                            ...(!form.get('password') && { password: 'Enter the password.' }),
                        };
                    }

                    onSave(username);
                }}
            >
                {(errors) => (
                    <>
                        <Field id="account-vendor" label="Plug maker">
                            <Choice id="account-vendor" name="vendor" options={[{ value: 'tplink', label: 'TP-Link (Tapo app)' }]} />
                        </Field>
                        <Field
                            id="account-username"
                            name="username"
                            inputMode="email"
                            label="Username"
                            hint="The email the Tapo app signs in with."
                            autoComplete="off"
                            error={errors.username}
                        />
                        <Field
                            id="account-password"
                            name="password"
                            type="password"
                            label="Password"
                            hint={SEALED}
                            autoComplete="off"
                            error={errors.password}
                        />
                    </>
                )}
            </OnlyForm>
        </FormOverlay>
    );
}

export function NewPassword({ account, onSave, onClose }: { account: Account; onSave: () => void; onClose: () => void }) {
    return (
        <FormOverlay title={`New password for ${account.username}`} onClose={onClose}>
            <OnlyForm
                save="Save the password"
                saving="Saving…"
                send={(form) => (form.get('password') ? onSave() : { password: 'Enter the password.' })}
            >
                {(errors) => (
                    <Field
                        id="new-password"
                        name="password"
                        type="password"
                        autoComplete="off"
                        label="Password"
                        hint={`The one set in the Tapo app for this account. ${SEALED}`}
                        error={errors.password}
                    />
                )}
            </OnlyForm>
        </FormOverlay>
    );
}

export function AddByHand({
    accounts,
    machines,
    onSave,
    onClose,
}: {
    accounts: Account[];
    machines: Machine[];
    onSave: (plug: Plug) => void;
    onClose: () => void;
}) {
    const [machine, setMachine] = useState('');

    return (
        <FormOverlay title="Add a plug by hand" onClose={onClose}>
            <OnlyForm
                save="Add the plug"
                saving="Adding…"
                send={(form) => {
                    const mac = String(form.get('mac') ?? '').toUpperCase();

                    if (!/^([0-9A-F]{2}:){5}[0-9A-F]{2}$/.test(mac)) {
                        return { mac: 'Enter the MAC address, like AA:BB:CC:DD:EE:01.' };
                    }

                    onSave({ mac, model: '', ip: String(form.get('ip') ?? ''), machine: machine || null, word: 'Offline' });
                }}
            >
                {(errors) => (
                    <>
                        <Field
                            id="register-mac"
                            name="mac"
                            label="MAC address"
                            hint="Printed on the plug and shown in the Tapo app."
                            autoComplete="off"
                            placeholder="AA:BB:CC:DD:EE:01"
                            error={errors.mac}
                        />
                        <Field id="register-ip" name="ip" label="IP address (optional)" inputMode="decimal" autoComplete="off" />
                        <Field id="register-driver" label="Plug type">
                            <Choice id="register-driver" name="driver" options={[{ value: 'tapo.p110m', label: 'tapo.p110m' }]} />
                        </Field>
                        <Field id="register-account" label="Account">
                            <Choice
                                id="register-account"
                                name="account"
                                options={accounts.map((a) => ({ value: a.id, label: a.username }))}
                            />
                        </Field>
                        <MachineField id="register-machine" machines={machines} value={machine} onChange={setMachine} />
                    </>
                )}
            </OnlyForm>
        </FormOverlay>
    );
}
