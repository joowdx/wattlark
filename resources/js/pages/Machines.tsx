import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Heading from '@/components/Heading';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Choice from '@/components/Choice';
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

            <div className="max-w-2xl space-y-4">
                <Heading
                    title="Machines"
                    description={
                        machines.length === 0
                            ? 'No machines yet. Add each washer and dryer, then put its plug on it.'
                            : `${inUse.length} in use${noPlug > 0 ? `, ${noPlug} without a plug` : ''}.`
                    }
                />
                {adding ? (
                    <AddMachine
                        shopId={shopId}
                        kinds={kinds}
                        old={old}
                        errors={pageErrors}
                        onCancel={() => setAdding(false)}
                    />
                ) : (
                    <Button onClick={() => setAdding(true)}>Add machine</Button>
                )}
            </div>

            {machines.length > 0 && (
                <ul className="max-w-2xl divide-y overflow-hidden rounded-xl border bg-card shadow-xs">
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
            )}
            {machines.length > 0 && (
                <p className="text-sm text-muted-foreground">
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
            className="flex max-w-md flex-col gap-6 rounded-xl border p-4"
        >
            {({ processing }) => (
                <>
                    <FormError errors={errors} />
                    <Field
                        id="machine-name"
                        name="name"
                        label="Name"
                        hint="As it is labelled on the floor, such as Washer 3."
                        defaultValue={old.name}
                        error={errors.name}
                    />
                    <Field id="machine-kind" label="Kind" error={errors.kind}>
                        <Choice
                            id="machine-kind"
                            name="kind"
                            defaultValue={old.kind}
                            aria-invalid={errors.kind ? true : undefined}
                            options={kinds.map((k) => ({
                                value: k,
                                label: labels.machine_kinds[k] ?? k,
                            }))}
                        />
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
            className={cn('px-4 py-3', !machine.active && 'bg-muted/50')}
        >
            <div className="flex items-center justify-between gap-3">
                <div className="min-w-0 space-y-1">
                    <h2 className="text-sm font-medium">
                        {machine.name}{' '}
                        <span className="font-normal text-muted-foreground">
                            {labels.machine_kinds[machine.kind] ?? machine.kind}
                        </span>
                    </h2>
                    <div className="truncate text-sm text-muted-foreground tabular-nums">
                        {plug
                            ? [plug.model, plug.mac].filter(Boolean).join(' · ')
                            : 'No plug'}
                    </div>
                    <div
                        className={cn(
                            'text-sm',
                            !machine.active
                                ? 'font-medium'
                                : !plug && 'font-medium text-destructive',
                        )}
                    >
                        {state}
                    </div>
                </div>
                <Button
                    variant="outline"
                    size="sm"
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
            className="flex flex-col gap-6"
        >
            {({ processing }) => (
                <>
                    <Field
                        id={`${id}-name`}
                        name="name"
                        label="Name"
                        defaultValue={old?.name ?? machine.name}
                        error={errors?.name}
                    />
                    <Field
                        id={`${id}-active`}
                        label="In use"
                        error={errors?.active}
                    >
                        <Choice
                            id={`${id}-active`}
                            name="active"
                            defaultValue={
                                old?.active ?? (machine.active ? '1' : '0')
                            }
                            aria-invalid={errors?.active ? true : undefined}
                            options={[
                                {
                                    value: '1',
                                    label: 'Yes: on the status page',
                                },
                                {
                                    value: '0',
                                    label: 'No: hidden, readings kept',
                                },
                            ]}
                        />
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
            className="flex flex-col gap-6"
        >
            <input type="hidden" name="move" value="0" />
            <Field id={id} label="Plug" error={error}>
                <Choice
                    id={id}
                    name="device_id"
                    value={choice}
                    onValueChange={setChoice}
                    aria-invalid={error ? true : undefined}
                    options={[
                        { value: '', label: 'No plug' },
                        ...devices.map((d) => {
                            const h = holderOf(d);
                            const on = h
                                ? ` — on ${h.name}`
                                : ' — on no machine';

                            return {
                                value: d.id,
                                label: `${d.mac}${h?.id === machine.id ? '' : on}${d.enabled ? '' : ' (disabled)'}`,
                            };
                        }),
                    ]}
                />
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
