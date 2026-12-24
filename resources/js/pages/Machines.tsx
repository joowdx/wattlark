import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import ConfirmButton from '@/components/ConfirmButton';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Choice from '@/components/Choice';
import Mosaic from '@/components/Mosaic';
import PageHeader from '@/components/PageHeader';
import Picture from '@/components/Picture';
import Row from '@/components/Row';
import SetupTabs from '@/components/SetupTabs';
import { Button } from '@/components/ui/button';
import { PANEL } from '@/lib/look';
import { cn } from '@/lib/utils';
import { machinePlugs, machines as machineRoutes } from '@/lib/routes';
import type {
    FormErrors,
    ItemKind,
    Machine,
    ProfileOption,
    SharedProps,
} from '@/types';

/** A form's fields, two in a line where there is room. */
const FIELDS = 'grid grid-cols-1 gap-5 min-[821px]:grid-cols-2';

type MachinePlug = {
    id: string;
    mac: string;
    model: string | null;
    enabled: boolean;
    machine_id: string | null;
};

/** Machines of the shop in floor order: add, rename, take out of use, put a plug on (005 AS3-1 to AS3-3). */
export default function Machines({
    machines,
    devices,
    kinds,
    profiles,
}: {
    machines: Machine[];
    devices: MachinePlug[];
    kinds: string[];
    profiles: ProfileOption[];
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const shopId = currentShop!.id;
    const [adding, setAdding] = useState(false);
    const inUse = machines.filter((m) => m.active);
    const noPlug = inUse.filter((m) => m.device_id === null).length;

    return (
        <>
            <PageHeader
                label="Setup"
                title="Machines"
                picture={
                    machines.length > 0 && (
                        <Mosaic
                            of={machines.map((m) => ({
                                kind: m.kind as ItemKind,
                            }))}
                        />
                    )
                }
            >
                {machines.length === 0
                    ? 'No machines yet. Add each washer and dryer, then put its plug on it.'
                    : `${inUse.length} in use${noPlug > 0 ? `, ${noPlug} without a plug` : ''}.`}
            </PageHeader>
            <SetupTabs shopId={shopId} current="machines" />
            {adding ? (
                <AddMachine
                    shopId={shopId}
                    kinds={kinds}
                    profiles={profiles}
                    onDone={() => setAdding(false)}
                />
            ) : (
                <Button className="self-start" onClick={() => setAdding(true)}>
                    Add machine
                </Button>
            )}
            {machines.length > 0 && (
                <ul className="flex flex-col gap-3">
                    {machines.map((m) => (
                        <MachineItem
                            key={m.id}
                            machine={m}
                            machines={machines}
                            devices={devices}
                            kinds={kinds}
                            profiles={profiles}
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
        </>
    );
}

Machines.layout = { title: 'Machines', section: 'setup', tint: '#333333' };

function AddMachine({
    shopId,
    kinds,
    profiles,
    onDone,
}: {
    shopId: string;
    kinds: string[];
    profiles: ProfileOption[];
    onDone: () => void;
}) {
    const { labels } = usePage<SharedProps>().props;
    const [kind, setKind] = useState(kinds[0] ?? '');

    return (
        <Form
            {...machineRoutes.store.form(shopId)}
            onSuccess={onDone}
            disableWhileProcessing
            className={cn(PANEL, FIELDS)}
        >
            {({ processing, errors }) => (
                <>
                    <FormError errors={errors} className="col-span-full" />
                    <Field
                        id="machine-name"
                        name="name"
                        label="Name"
                        hint="As it is labelled on the floor, such as Washer 3."
                        error={errors.name}
                    />
                    <Field id="machine-kind" label="Kind" error={errors.kind}>
                        <Choice
                            id="machine-kind"
                            name="kind"
                            value={kind}
                            onValueChange={setKind}
                            aria-invalid={errors.kind ? true : undefined}
                            options={kinds.map((k) => ({
                                value: k,
                                label: labels.machine_kinds[k] ?? k,
                            }))}
                        />
                    </Field>
                    <ProfileField
                        key={kind}
                        id="machine-profile"
                        kind={kind}
                        profiles={profiles}
                        error={errors.profile_id}
                    />
                    <div className="col-span-full flex flex-wrap gap-3">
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
                            onClick={onDone}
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
    kinds,
    profiles,
}: {
    machine: Machine;
    machines: Machine[];
    devices: MachinePlug[];
    kinds: string[];
    profiles: ProfileOption[];
}) {
    const { labels } = usePage<SharedProps>().props;
    const [open, setOpen] = useState(false);
    const profile = profiles.find((p) => p.id === machine.profile_id);
    const plug = devices.find((d) => d.id === machine.device_id);
    const editor = `machine-${machine.id}-edit`;
    const state = !machine.active
        ? 'Not in use'
        : !plug
          ? 'No plug'
          : !plug.enabled
            ? 'Plug disabled'
            : 'Plug assigned';

    return (
        <Row
            id={`machine-${machine.id}`}
            data-machine={machine.id}
            picture={
                <Picture
                    kind={machine.kind as ItemKind}
                    dimmed={!machine.active}
                    size={64}
                />
            }
            title={machine.name}
            actions={
                <Button
                    variant="outline"
                    aria-expanded={open}
                    aria-controls={editor}
                    aria-label={`${open ? 'Close' : 'Edit'} ${machine.name}`}
                    onClick={() => setOpen(!open)}
                >
                    {open ? 'Close' : 'Edit'}
                </Button>
            }
            below={
                open && (
                    <div id={editor} className="flex flex-col gap-5">
                        <EditMachine
                            machine={machine}
                            kinds={kinds}
                            profiles={profiles}
                        />
                        <AssignPlug
                            machine={machine}
                            machines={machines}
                            devices={devices}
                        />
                    </div>
                )
            }
        >
            <p className="wrap-anywhere tabular-nums">
                {[
                    labels.machine_kinds[machine.kind] ?? machine.kind,
                    plug?.model,
                    plug?.mac,
                    !plug && !machine.active && 'No plug',
                ]
                    .filter(Boolean)
                    .join(' · ')}
            </p>
            <p
                className={cn(
                    !machine.active
                        ? 'font-semibold text-foreground'
                        : !plug && 'font-semibold text-destructive',
                )}
            >
                {state}
            </p>
            {profile && (
                <p data-profile>
                    Detected by {profileLabel(profile, profiles)}
                </p>
            )}
        </Row>
    );
}

function EditMachine({
    machine,
    kinds,
    profiles,
}: {
    machine: Machine;
    kinds: string[];
    profiles: ProfileOption[];
}) {
    const { labels } = usePage<SharedProps>().props;
    const id = `machine-${machine.id}`;
    const [kind, setKind] = useState(machine.kind);

    return (
        <Form
            {...machineRoutes.update.form(machine.id)}
            options={{ preserveScroll: true }}
            disableWhileProcessing
            className={cn(FIELDS, 'border-t pt-5')}
        >
            {({ processing, errors }) => (
                <>
                    <FormError errors={errors} className="col-span-full" />
                    <Field
                        id={`${id}-name`}
                        name="name"
                        label="Name"
                        defaultValue={machine.name}
                        error={errors.name}
                    />
                    <Field
                        id={`${id}-active`}
                        label="In use"
                        error={errors.active}
                    >
                        <Choice
                            id={`${id}-active`}
                            name="active"
                            defaultValue={machine.active ? '1' : '0'}
                            aria-invalid={errors.active ? true : undefined}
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
                    <Field
                        id={`${id}-kind`}
                        label="Kind"
                        hint="A machine set up as the wrong kind is counted by the wrong rules."
                        error={errors.kind}
                    >
                        <Choice
                            id={`${id}-kind`}
                            name="kind"
                            value={kind}
                            onValueChange={setKind}
                            aria-invalid={errors.kind ? true : undefined}
                            options={kinds.map((k) => ({
                                value: k,
                                label: labels.machine_kinds[k] ?? k,
                            }))}
                        />
                    </Field>
                    <ProfileField
                        key={kind}
                        id={`${id}-profile`}
                        kind={kind}
                        profiles={profiles}
                        defaultValue={
                            kind === machine.kind
                                ? machine.profile_id
                                : undefined
                        }
                        hint="A change applies from the next cycle; a running cycle keeps its profile."
                        error={errors.profile_id}
                    />
                    <Button
                        type="submit"
                        variant="outline"
                        className="col-span-full justify-self-start"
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

/** A profile in words: its name, its version when the key has several, and whether it is validated. */
function profileLabel(p: ProfileOption, all: ProfileOption[]): string {
    const versions = all.filter((o) => o.key === p.key).length;
    const name = versions > 1 ? `${p.name}, version ${p.version}` : p.name;

    return `${name}, ${p.validated ? 'validated' : 'not validated'}`;
}

/** The profile that detects the machine's cycles; the newest general one for its kind by default. */
function ProfileField({
    id,
    kind,
    profiles,
    defaultValue,
    hint,
    error,
}: {
    id: string;
    kind: string;
    profiles: ProfileOption[];
    defaultValue?: string;
    hint?: string;
    error?: string;
}) {
    const options = profiles.filter((p) => p.kind === kind);
    const general = options.find((p) => p.key === `general-${kind}`);

    return (
        <Field
            id={id}
            label="Cycle profile"
            hint={
                hint ??
                'How its cycles are told apart. A general profile works for any machine of this kind.'
            }
            error={error}
        >
            <Choice
                id={id}
                name="profile_id"
                defaultValue={defaultValue ?? general?.id}
                aria-invalid={error ? true : undefined}
                options={options.map((p) => ({
                    value: p.id,
                    label: profileLabel(p, profiles),
                }))}
            />
        </Field>
    );
}

/**
 * The machine's plug. Choosing a plug another machine holds asks first, then moves it (`move`);
 * sent without that confirmation, the server names the holder instead (AS3-3).
 */
function AssignPlug({
    machine,
    machines,
    devices,
}: {
    machine: Machine;
    machines: Machine[];
    devices: MachinePlug[];
}) {
    const [choice, setChoice] = useState(
        machine.device_id === null ? '' : String(machine.device_id),
    );
    const [busy, setBusy] = useState(false);
    const [errors, setErrors] = useState<FormErrors>({});
    const error = errors.device_id;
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
            machinePlugs.update.url(machine.id),
            { device_id: choice === '' ? null : choice, move },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
                onError: setErrors,
                onSuccess: () => setErrors({}),
            },
        );
    const unchanged = choice === String(machine.device_id ?? '');

    return (
        <form
            onSubmit={(e) => {
                e.preventDefault();
                send(false);
            }}
            className="flex flex-wrap items-end gap-3 border-t pt-5"
        >
            {error === undefined && (
                <FormError errors={errors} className="basis-full" />
            )}
            <Field
                id={id}
                label="Plug"
                error={error}
                className="max-w-md min-w-0 flex-[1_1_16rem]"
            >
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
