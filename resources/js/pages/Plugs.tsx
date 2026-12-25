import { Form, router, usePage } from '@inertiajs/react';
import { Plug } from 'lucide-react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import GapBadge from '@/components/GapBadge';
import Choice from '@/components/Choice';
import Empty from '@/components/Empty';
import Picture from '@/components/Picture';
import PlugAccounts from '@/components/PlugAccounts';
import Row from '@/components/Row';
import ScanForm from '@/components/ScanForm';
import SectionHeading from '@/components/SectionHeading';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
import { accountPasswords, plugEnablements, plugs } from '@/lib/routes';
import { counted, setupLayout } from '@/lib/setup';
import { cn } from '@/lib/utils';
import type {
    Account,
    FormErrors,
    ItemKind,
    Machine,
    SharedProps,
} from '@/types';

export type PlugRow = {
    id: string;
    mac: string;
    ip: string | null;
    driver: string;
    model: string | null;
    account_id: string;
    machine_id: string | null;
    enabled: boolean;
    state: string;
    /** The state in words; a server-side gap reads No reading (spec 009). */
    word: string;
};

type Old = Partial<
    Record<
        'account_id' | 'target' | 'mac' | 'ip' | 'driver' | 'machine_id',
        string
    >
>;

/** The shop's plugs and the accounts they answer to (005 AS1-6 to AS1-9, 019 US2). */
export default function Plugs({
    devices,
    accounts,
    vendors,
    machines,
    drivers,
    old,
}: {
    devices: PlugRow[];
    accounts: Account[];
    vendors: string[];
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
        <>
            <SetupHeader
                page="plugs"
                shopId={shopId}
                now={[
                    counted(devices.length, 'plug'),
                    accounts.some((a) => a.status === 'needs_password')
                        ? 'a password is needed'
                        : counted(accounts.length, 'account'),
                ]}
            />
            <FormError errors={errors} />
            {refused && <Reenter shopId={shopId} account={refused} />}
            <PlugAccounts
                shopId={shopId}
                accounts={accounts}
                vendors={vendors}
            />
            {accounts.length > 0 && (
                <ScanForm
                    shopId={shopId}
                    accounts={accounts}
                    errors={old.mac === undefined ? errors : {}}
                    old={old}
                />
            )}
            {(accounts.length > 0 || devices.length > 0) && (
                <section
                    aria-labelledby="plugs-heading"
                    className="flex flex-col gap-4"
                >
                    <SectionHeading id="plugs-heading">
                        Plugs{' '}
                        <span className="text-muted-foreground">
                            {devices.length}
                        </span>
                    </SectionHeading>
                    {devices.length === 0 ? (
                        <Empty>
                            No plugs yet. Scan the network to find them, or add
                            one by its MAC address.
                        </Empty>
                    ) : (
                        <ul className="flex flex-col gap-3">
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
            )}
            {accounts.length > 0 && (
                <RegisterByHand
                    shopId={shopId}
                    accounts={accounts}
                    machines={machines}
                    drivers={drivers}
                    old={old.mac !== undefined ? old : {}}
                    errors={old.mac !== undefined ? errors : {}}
                />
            )}
        </>
    );
}

Plugs.layout = setupLayout('plugs');

/** The machine a plug is on, or a plug when it is on none. */
export function PlugPicture({ machine }: { machine?: Machine }) {
    return machine ? (
        <Picture kind={machine.kind as ItemKind} size={64} />
    ) : (
        <span
            aria-hidden="true"
            className="grid size-16 shrink-0 place-items-center rounded-md bg-accent"
        >
            <Plug className="size-7" />
        </span>
    );
}

/** One registered plug, anchored `#plug-{id}` (the Rust page's row). */
function PlugItem({ plug, machine }: { plug: PlugRow; machine?: Machine }) {
    const [busy, setBusy] = useState(false);
    const off = !plug.enabled;

    return (
        <Row
            id={`plug-${plug.id}`}
            data-device={plug.id}
            picture={<PlugPicture machine={machine} />}
            title={
                <span className="flex flex-wrap items-center gap-2">
                    {machine ? machine.name : 'Not assigned'}
                    <GapBadge state={plug.state} word={plug.word} />
                </span>
            }
            actions={
                off ? (
                    <Button
                        variant="outline"
                        disabled={busy}
                        aria-busy={busy || undefined}
                        onClick={() =>
                            router.post(
                                plugEnablements.store.url(plug.id),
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
                                plugEnablements.destroy.url(plug.id),
                                {},
                                {
                                    preserveScroll: true,
                                    onStart: () => setBusy(true),
                                    onFinish: () => setBusy(false),
                                },
                            )
                        }
                        variant="outline"
                    >
                        Disable
                    </ConfirmButton>
                )
            }
        >
            <p className="wrap-anywhere tabular-nums">
                {[plug.model, plug.ip, plug.mac].filter(Boolean).join(' · ')}
            </p>
        </Row>
    );
}

/** AS1-9: the plugs refused the account's password; enter it again and come back here. */
function Reenter({ shopId, account }: { shopId: string; account: Account }) {
    return (
        <Form
            {...accountPasswords.update.form(account.id)}
            resetOnError={['password']}
            disableWhileProcessing
            className={cn(PANEL, 'flex flex-col gap-5')}
        >
            {({ errors, processing }) => (
                <>
                    <p className="font-semibold">
                        The plugs refused this account&rsquo;s password.
                    </p>
                    <input
                        type="hidden"
                        name="back"
                        value={plugs.index.url(shopId)}
                    />
                    <Field
                        id="reenter-password"
                        name="password"
                        type="password"
                        autoComplete="off"
                        label={`Password for ${account.username}`}
                        hint="The one set in the Tapo app for this account."
                        error={errors.password}
                        className="max-w-md"
                    />
                    <Button
                        type="submit"
                        className="self-start"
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
            <Choice
                id={id}
                name="machine_id"
                defaultValue={defaultValue ?? ''}
                aria-invalid={error ? true : undefined}
                options={[
                    { value: '', label: 'No machine yet' },
                    ...machines
                        .filter((m) => m.active && m.device_id === null)
                        .map((m) => ({ value: m.id, label: m.name })),
                ]}
            />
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
    shopId: string;
    accounts: Account[];
    machines: Machine[];
    drivers: string[];
    old: Old;
    errors: FormErrors;
}) {
    return (
        <section
            aria-labelledby="register-heading"
            className="flex flex-col gap-4"
        >
            <SectionHeading
                id="register-heading"
                note="The MAC address is printed on the plug and shown in the Tapo app."
            >
                Add a plug by hand
            </SectionHeading>
            <Form
                {...plugs.store.form(shopId)}
                id="register"
                disableWhileProcessing
                className={cn(
                    PANEL,
                    'grid grid-cols-1 gap-5 min-[821px]:grid-cols-2',
                )}
            >
                {({ processing }) => (
                    <>
                        <Field
                            id="register-mac"
                            name="mac"
                            label="MAC address"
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
                            <Choice
                                id="register-driver"
                                name="driver"
                                defaultValue={old.driver}
                                options={drivers.map((d) => ({
                                    value: d,
                                    label: d,
                                }))}
                            />
                        </Field>
                        <Field
                            id="register-account"
                            label="Account"
                            error={errors.account_id}
                        >
                            <Choice
                                id="register-account"
                                name="account_id"
                                defaultValue={old.account_id}
                                options={accounts.map((a) => ({
                                    value: a.id,
                                    label: a.username,
                                }))}
                            />
                        </Field>
                        <MachineSelect
                            id="register-machine"
                            machines={machines}
                            defaultValue={old.machine_id}
                            error={errors.machine_id}
                        />
                        <Button
                            type="submit"
                            className="col-span-full justify-self-start"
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
