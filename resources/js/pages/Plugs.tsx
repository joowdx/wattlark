import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import NativeSelect from '@/components/NativeSelect';
import ScanForm from '@/components/ScanForm';
import SetupNav from '@/components/SetupNav';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import { password } from '@/actions/App/Http/Controllers/Web/AccountsController';
import {
    disable,
    enable,
    index,
    store,
} from '@/actions/App/Http/Controllers/Web/PlugsController';
import type { Account, FormErrors, Machine, SharedProps } from '@/types';

export type PlugRow = {
    id: number;
    mac: string;
    ip: string | null;
    driver: string;
    model: string | null;
    account_id: number;
    machine_id: number | null;
    enabled: boolean;
    state: string;
};

type Old = Partial<
    Record<
        'account_id' | 'target' | 'mac' | 'ip' | 'driver' | 'machine_id',
        string
    >
>;

/** Plugs of the shop: scan for them, add one by hand, switch one off (005 AS1-6 to AS1-9). */
export default function Plugs({
    devices,
    accounts,
    machines,
    drivers,
    old,
}: {
    devices: PlugRow[];
    accounts: Account[];
    machines: Machine[];
    drivers: string[];
    old: Old;
}) {
    const { currentShop, errors } = usePage<
        SharedProps & { errors: FormErrors }
    >().props;
    const shopId = currentShop!.id;
    const refused =
        errors._code === 'password_refused'
            ? accounts.find((a) => String(a.id) === old.account_id)
            : undefined;
    const byId = new Map(machines.map((m) => [m.id, m]));

    return (
        <AppLayout title="Plugs" section="setup">
            <SetupNav shopId={shopId} current="plugs" />

            <div className="border-b border-border px-4 pt-5 pb-6 md:px-0">
                <h1 className="text-2xl font-semibold tracking-[-0.01em]">
                    Plugs
                </h1>
                <p className="mt-1 mb-4 text-muted-foreground">
                    Signs in with the shop&rsquo;s TP-Link account. Scanning
                    reads the shop network only.
                </p>
                <div className="mb-4 empty:hidden">
                    <FormError errors={errors} />
                </div>
                {refused && <Reenter shopId={shopId} account={refused} />}
                <ScanForm
                    shopId={shopId}
                    accounts={accounts}
                    errors={old.mac === undefined ? errors : {}}
                    old={old}
                />
            </div>

            <section
                aria-labelledby="plugs-heading"
                className="border-b border-rule"
            >
                <h2
                    id="plugs-heading"
                    className="px-4 pt-[18px] pb-1.5 text-[15px] font-semibold md:px-0"
                >
                    Registered{' '}
                    <span className="font-normal text-muted-foreground">
                        {devices.length}
                    </span>
                </h2>
                {devices.length === 0 ? (
                    <p className="border-t border-border px-4 py-3 text-muted-foreground md:px-0">
                        No plugs yet. Scan the network to find them, or add one
                        by its MAC address below.
                    </p>
                ) : (
                    <ul>
                        {devices.map((d) => (
                            <PlugItem
                                key={d.id}
                                plug={d}
                                machine={
                                    d.machine_id === null
                                        ? undefined
                                        : byId.get(d.machine_id)
                                }
                            />
                        ))}
                    </ul>
                )}
            </section>

            {accounts.length > 0 && (
                <RegisterByHand
                    shopId={shopId}
                    accounts={accounts}
                    machines={machines}
                    drivers={drivers}
                    old={errors._code && old.mac !== undefined ? old : {}}
                    errors={old.mac !== undefined ? errors : {}}
                />
            )}
        </AppLayout>
    );
}

/** One registered plug, anchored `#plug-{id}` (the Rust page's row). */
function PlugItem({ plug, machine }: { plug: PlugRow; machine?: Machine }) {
    const { labels } = usePage<SharedProps>().props;
    const [busy, setBusy] = useState(false);
    const off = !plug.enabled;
    const state = labels.states[plug.state] ?? plug.state;

    return (
        <li
            id={`plug-${plug.id}`}
            data-device={plug.id}
            className="flex items-center justify-between gap-3 border-t border-border px-4 py-2.5 md:px-0"
        >
            <div className="min-w-0">
                <div className="font-semibold">
                    {machine ? machine.name : 'Not assigned'}
                </div>
                <div className="text-[13px] break-all text-muted-foreground tabular-nums">
                    {[plug.model, plug.ip, plug.mac]
                        .filter(Boolean)
                        .join(' · ')}
                </div>
                <div
                    className={
                        plug.state === 'gap' || off
                            ? 'text-[13px] font-semibold'
                            : 'text-[13px]'
                    }
                >
                    {state}
                </div>
            </div>
            {off ? (
                <Button
                    disabled={busy}
                    aria-busy={busy || undefined}
                    onClick={() =>
                        router.post(
                            enable.url(plug.id),
                            {},
                            {
                                preserveScroll: true,
                                onStart: () => setBusy(true),
                                onFinish: () => setBusy(false),
                            },
                        )
                    }
                >
                    {busy ? 'Enabling…' : 'Enable'}
                </Button>
            ) : (
                <ConfirmButton
                    title="Disable this plug?"
                    description="It stops being recorded until you enable it again. Readings already kept stay."
                    confirmLabel="Disable plug"
                    busyLabel="Disabling…"
                    processing={busy}
                    onConfirm={() =>
                        router.post(
                            disable.url(plug.id),
                            {},
                            {
                                preserveScroll: true,
                                onStart: () => setBusy(true),
                                onFinish: () => setBusy(false),
                            },
                        )
                    }
                >
                    Disable
                </ConfirmButton>
            )}
        </li>
    );
}

/** AS1-9: the plugs refused the account's password; enter it again and come back here. */
function Reenter({ shopId, account }: { shopId: number; account: Account }) {
    return (
        <Form
            {...password.form(account.id)}
            resetOnError={['password']}
            disableWhileProcessing
            className="mb-6 flex flex-col gap-[18px] border-l-2 border-rule pl-4"
        >
            {({ errors, processing }) => (
                <>
                    <input
                        type="hidden"
                        name="back"
                        value={index.url(shopId)}
                    />
                    <Field
                        id="reenter-password"
                        name="password"
                        type="password"
                        autoComplete="off"
                        required
                        label={`Password for ${account.login}`}
                        hint="The one set in the Tapo app for this account."
                        error={errors.password}
                    />
                    <Button
                        type="submit"
                        variant="strong"
                        disabled={processing}
                        aria-busy={processing || undefined}
                    >
                        {processing ? 'Saving…' : 'Save the password'}
                    </Button>
                </>
            )}
        </Form>
    );
}

export function MachineSelect({
    id,
    machines,
    defaultValue,
    error,
}: {
    id: string;
    machines: Machine[];
    defaultValue?: string;
    error?: string;
}) {
    return (
        <Field id={id} label="Machine" error={error}>
            <NativeSelect
                id={id}
                name="machine_id"
                defaultValue={defaultValue ?? ''}
                aria-invalid={error ? true : undefined}
            >
                <option value="">No machine yet</option>
                {machines
                    .filter((m) => m.active && m.device_id === null)
                    .map((m) => (
                        <option key={m.id} value={m.id}>
                            {m.name}
                        </option>
                    ))}
            </NativeSelect>
        </Field>
    );
}

/** Add a plug the scan cannot reach, by its MAC address. */
function RegisterByHand({
    shopId,
    accounts,
    machines,
    drivers,
    old,
    errors,
}: {
    shopId: number;
    accounts: Account[];
    machines: Machine[];
    drivers: string[];
    old: Old;
    errors: FormErrors;
}) {
    return (
        <section
            aria-labelledby="register-heading"
            className="px-4 pt-[18px] pb-8 md:px-0"
        >
            <h2
                id="register-heading"
                className="pb-1 text-[15px] font-semibold"
            >
                Add a plug by hand
            </h2>
            <p className="mb-4 text-[13px] text-muted-foreground">
                The MAC address is printed on the plug and shown in the Tapo
                app.
            </p>
            <Form
                {...store.form(shopId)}
                id="register"
                disableWhileProcessing
                className="flex max-w-md flex-col gap-[18px]"
            >
                {({ processing }) => (
                    <>
                        <Field
                            id="register-mac"
                            name="mac"
                            label="MAC address"
                            required
                            autoComplete="off"
                            placeholder="AA:BB:CC:DD:EE:01"
                            defaultValue={old.mac}
                            error={errors.mac}
                        />
                        <Field
                            id="register-ip"
                            name="ip"
                            label="IP address (optional)"
                            inputMode="decimal"
                            autoComplete="off"
                            defaultValue={old.ip}
                            error={errors.ip}
                        />
                        <Field
                            id="register-driver"
                            label="Plug type"
                            error={errors.driver}
                        >
                            <NativeSelect
                                id="register-driver"
                                name="driver"
                                defaultValue={old.driver}
                            >
                                {drivers.map((d) => (
                                    <option key={d} value={d}>
                                        {d}
                                    </option>
                                ))}
                            </NativeSelect>
                        </Field>
                        <Field
                            id="register-account"
                            label="Account"
                            error={errors.account_id}
                        >
                            <NativeSelect
                                id="register-account"
                                name="account_id"
                                defaultValue={old.account_id}
                            >
                                {accounts.map((a) => (
                                    <option key={a.id} value={a.id}>
                                        {a.login}
                                    </option>
                                ))}
                            </NativeSelect>
                        </Field>
                        <MachineSelect
                            id="register-machine"
                            machines={machines}
                            defaultValue={old.machine_id}
                            error={errors.machine_id}
                        />
                        <Button
                            type="submit"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Adding…' : 'Add the plug'}
                        </Button>
                    </>
                )}
            </Form>
        </section>
    );
}
