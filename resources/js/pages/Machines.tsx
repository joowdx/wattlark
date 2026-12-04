import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import NativeSelect from '@/components/NativeSelect';
import SetupNav from '@/components/SetupNav';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import { cn } from '@/lib/utils';
import {
    plug as putPlug,
    store,
    update,
} from '@/actions/App/Http/Controllers/Web/MachinesController';
import type { FormErrors, Machine, SharedProps } from '@/types';

type MachinePlug = {
    id: number;
    mac: string;
    model: string | null;
    enabled: boolean;
    machine_id: number | null;
};

type Old = Partial<Record<'name' | 'kind' | 'active' | 'device_id', string>>;

/** Machines of the shop in floor order: add, rename, take out of use, put a plug on (005 AS3-1 to AS3-3). */
export default function Machines({
    machines,
    devices,
    kinds,
    old,
}: {
    machines: Machine[];
    devices: MachinePlug[];
    kinds: string[];
    old: Old;
}) {
    const { currentShop, errors } = usePage<
        SharedProps & { errors: FormErrors }
    >().props;
    const shopId = currentShop!.id;
    // A refusal of one machine's row shows in that row; any other above the add form.
    const rowId = errors._machine ? Number(errors._machine) : null;
    const pageErrors = rowId === null ? errors : {};
    const [adding, setAdding] = useState(
        rowId === null && errors._code !== undefined,
    );
    const inUse = machines.filter((m) => m.active);
    const noPlug = inUse.filter((m) => m.device_id === null).length;

    return (
        <AppLayout title="Machines" section="setup">
            <SetupNav shopId={shopId} current="machines" />

            <div className="border-b border-border px-4 pt-5 pb-4 md:px-0">
                <h1 className="text-2xl font-semibold tracking-[-0.01em]">
                    Machines
                </h1>
                <p className="mt-1 mb-3.5 text-muted-foreground">
                    {machines.length === 0
                        ? 'No machines yet. Add each washer and dryer, then put its plug on it.'
                        : `${inUse.length} in use${noPlug > 0 ? `, ${noPlug} without a plug` : ''}.`}
                </p>
                {adding ? (
                    <AddMachine
                        shopId={shopId}
                        kinds={kinds}
                        old={old}
                        errors={pageErrors}
                        onCancel={() => setAdding(false)}
                    />
                ) : (
                    <Button
                        className="w-full md:w-auto"
                        onClick={() => setAdding(true)}
                    >
                        Add machine
                    </Button>
                )}
            </div>

            <ul>
                {machines.map((m) => (
                    <MachineItem
                        key={m.id}
                        machine={m}
                        machines={machines}
                        devices={devices}
                        errors={rowId === m.id ? errors : undefined}
                        old={rowId === m.id ? old : undefined}
                    />
                ))}
            </ul>
            {machines.length > 0 && (
                <p className="mx-4 mt-3 mb-8 text-[13px] text-muted-foreground md:mx-0">
                    A machine taken out of use keeps its recorded readings and
                    events.
                </p>
            )}
        </AppLayout>
    );
}

function AddMachine({
    shopId,
    kinds,
    old,
    errors,
    onCancel,
}: {
    shopId: number;
    kinds: string[];
    old: Old;
    errors: FormErrors;
    onCancel: () => void;
}) {
    const { labels } = usePage<SharedProps>().props;

    return (
        <Form
            {...store.form(shopId)}
            disableWhileProcessing
            className="flex max-w-md flex-col gap-[18px]"
        >
            {({ processing }) => (
                <>
                    <FormError errors={errors} />
                    <Field
                        id="machine-name"
                        name="name"
                        label="Name"
                        hint="As it is labelled on the floor, such as Washer 3."
                        required
                        maxLength={100}
                        defaultValue={old.name}
                        error={errors.name}
                    />
                    <Field id="machine-kind" label="Kind" error={errors.kind}>
                        <NativeSelect
                            id="machine-kind"
                            name="kind"
                            defaultValue={old.kind}
                        >
                            {kinds.map((k) => (
                                <option key={k} value={k}>
                                    {labels.machine_kinds[k] ?? k}
                                </option>
                            ))}
                        </NativeSelect>
                    </Field>
                    <div className="flex gap-3">
                        <Button
                            type="submit"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Adding…' : 'Add the machine'}
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            onClick={onCancel}
                        >
                            Cancel
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}

/** One machine, anchored `#machine-{id}`; Edit opens its name, use and plug. */
function MachineItem({
    machine,
    machines,
    devices,
    errors,
    old,
}: {
    machine: Machine;
    machines: Machine[];
    devices: MachinePlug[];
    errors?: FormErrors;
    old?: Old;
}) {
    const { labels } = usePage<SharedProps>().props;
    const [open, setOpen] = useState(errors !== undefined);
    const plug = devices.find((d) => d.id === machine.device_id);
    const editor = `machine-${machine.id}-edit`;
    const state = !machine.active
        ? 'Not in use'
        : !plug
          ? 'Not recording: no plug assigned'
          : !plug.enabled
            ? 'Plug disabled'
            : 'Plug assigned';

    return (
        <li
            id={`machine-${machine.id}`}
            data-machine={machine.id}
            className={cn(
                'border-b border-border px-4 py-3 md:px-0',
                !machine.active && 'bg-muted md:-mx-3 md:px-3',
            )}
        >
            <div className="flex items-center justify-between gap-3">
                <div className="min-w-0">
                    <h2 className="text-[15px] font-semibold">
                        {machine.name}{' '}
                        <span className="font-normal text-muted-foreground">
                            {labels.machine_kinds[machine.kind] ?? machine.kind}
                        </span>
                    </h2>
                    <div className="truncate text-[13px] text-muted-foreground tabular-nums">
                        {plug
                            ? [plug.model, plug.mac].filter(Boolean).join(' · ')
                            : 'No plug'}
                    </div>
                    <div
                        className={cn(
                            'text-[13px]',
                            (!plug || !machine.active) && 'font-semibold',
                        )}
                    >
                        {state}
                    </div>
                </div>
                <Button
                    variant="outline"
                    className="min-w-16 flex-none"
                    aria-expanded={open}
                    aria-controls={editor}
                    aria-label={`${open ? 'Close' : 'Edit'} ${machine.name}`}
                    onClick={() => setOpen(!open)}
                >
                    {open ? 'Close' : 'Edit'}
                </Button>
            </div>
            {open && (
                <div
                    id={editor}
                    className="mt-4 flex max-w-md flex-col gap-6 pb-2"
                >
                    {errors?._form && errors.device_id === undefined && (
                        <FormError errors={errors} />
                    )}
                    <EditMachine machine={machine} errors={errors} old={old} />
                    <AssignPlug
                        machine={machine}
                        machines={machines}
                        devices={devices}
                        error={errors?.device_id}
                    />
                </div>
            )}
        </li>
    );
}

function EditMachine({
    machine,
    errors,
    old,
}: {
    machine: Machine;
    errors?: FormErrors;
    old?: Old;
}) {
    const id = `machine-${machine.id}`;

    return (
        <Form
            {...update.form(machine.id)}
            options={{ preserveScroll: true }}
            disableWhileProcessing
            className="flex flex-col gap-[18px]"
        >
            {({ processing }) => (
                <>
                    <Field
                        id={`${id}-name`}
                        name="name"
                        label="Name"
                        required
                        maxLength={100}
                        defaultValue={old?.name ?? machine.name}
                        error={errors?.name}
                    />
                    <Field
                        id={`${id}-active`}
                        label="In use"
                        error={errors?.active}
                    >
                        <NativeSelect
                            id={`${id}-active`}
                            name="active"
                            defaultValue={
                                old?.active ?? (machine.active ? '1' : '0')
                            }
                        >
                            <option value="1">Yes: on the status page</option>
                            <option value="0">No: hidden, readings kept</option>
                        </NativeSelect>
                    </Field>
                    <Button
                        type="submit"
                        variant="outline"
                        disabled={processing}
                        aria-busy={processing || undefined}
                    >
                        {processing ? 'Saving…' : 'Save'}
                    </Button>
                </>
            )}
        </Form>
    );
}

/**
 * The machine's plug. Choosing a plug another machine holds asks first, then moves it (`move=1`):
 * without script the form sends `move=0` and the server names the holder instead (AS3-3).
 */
function AssignPlug({
    machine,
    machines,
    devices,
    error,
}: {
    machine: Machine;
    machines: Machine[];
    devices: MachinePlug[];
    error?: string;
}) {
    const [choice, setChoice] = useState(
        machine.device_id === null ? '' : String(machine.device_id),
    );
    const [busy, setBusy] = useState(false);
    const id = `machine-${machine.id}-plug`;
    const holderOf = (d: MachinePlug) =>
        machines.find((m) => m.id === d.machine_id);
    const chosen = devices.find((d) => String(d.id) === choice);
    const holder =
        chosen && chosen.machine_id !== null && chosen.machine_id !== machine.id
            ? holderOf(chosen)
            : undefined;
    const send = (move: boolean) =>
        router.put(
            putPlug.url(machine.id),
            { device_id: choice, move: move ? '1' : '0' },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
            },
        );
    const unchanged = choice === String(machine.device_id ?? '');

    return (
        // Without script this posts to the 005 address, which takes the same form.
        <form
            action={putPlug.url(machine.id)}
            method="post"
            onSubmit={(e) => {
                e.preventDefault();
                send(false);
            }}
            className="flex flex-col gap-[18px]"
        >
            <input type="hidden" name="move" value="0" />
            <Field id={id} label="Plug" error={error}>
                <NativeSelect
                    id={id}
                    name="device_id"
                    value={choice}
                    onChange={(e) => setChoice(e.target.value)}
                    aria-invalid={error ? true : undefined}
                >
                    <option value="">No plug</option>
                    {devices.map((d) => {
                        const h = holderOf(d);
                        const on = h ? ` — on ${h.name}` : ' — on no machine';

                        return (
                            <option key={d.id} value={d.id}>
                                {d.mac}
                                {h?.id === machine.id ? '' : on}
                                {d.enabled ? '' : ' (disabled)'}
                            </option>
                        );
                    })}
                </NativeSelect>
            </Field>
            {holder ? (
                <ConfirmButton
                    title={`Move this plug to ${machine.name}?`}
                    description={`It is on ${holder.name} now. ${holder.name} will have no plug and stops recording until you give it one.`}
                    confirmLabel="Move the plug"
                    busyLabel="Moving…"
                    destructive={false}
                    processing={busy}
                    onConfirm={() => send(true)}
                >
                    Move the plug here
                </ConfirmButton>
            ) : (
                <Button
                    type="submit"
                    variant="outline"
                    disabled={busy || unchanged}
                    aria-busy={busy || undefined}
                >
                    {busy
                        ? 'Saving…'
                        : choice === ''
                          ? 'Take the plug off'
                          : 'Put this plug on'}
                </Button>
            )}
        </form>
    );
}
