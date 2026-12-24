import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import type { FormErrors } from '@/components/FormError';
import FormOverlay from '@/components/FormOverlay';
import {
    OverlayBody,
    OverlayDone,
    OverlayForm,
    OverlayPart,
} from '@/components/OverlayForm';
import { Separator } from '@/components/ui/separator';
import { profileLabel } from '@/lib/profiles';
import { machinePlugs, machines as routes } from '@/lib/routes';
import type { Machine, ProfileOption, SharedProps } from '@/types';

export type MachinePlug = {
    id: string;
    mac: string;
    model: string | null;
    enabled: boolean;
    machine_id: string | null;
};

/** Adds a machine to the shop, over the page. */
export function AddMachine({
    shopId,
    kinds,
    profiles,
    onClose,
}: {
    shopId: string;
    kinds: string[];
    profiles: ProfileOption[];
    onClose: () => void;
}) {
    return (
        <FormOverlay title="Add machine" onClose={onClose}>
            <OverlayForm
                form={routes.store.form(shopId)}
                save="Add the machine"
                saving="Adding…"
            >
                {({ errors }) => (
                    <>
                        <Field
                            id="machine-name"
                            name="name"
                            label="Name"
                            hint="As it is labelled on the floor, such as Washer 3."
                            autoComplete="off"
                            error={errors.name}
                        />
                        <KindAndProfile
                            id="machine"
                            kinds={kinds}
                            profiles={profiles}
                            profileHint="How its cycles are told apart. A general profile works for any machine of this kind."
                            errors={errors}
                        />
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}

/** A machine's details and its plug, over the page. Each is saved by itself (016 AS4-2). */
export function EditMachine({
    machine,
    machines,
    devices,
    kinds,
    profiles,
    onClose,
}: {
    machine: Machine;
    machines: Machine[];
    devices: MachinePlug[];
    kinds: string[];
    profiles: ProfileOption[];
    onClose: () => void;
}) {
    return (
        <FormOverlay title={`Edit ${machine.name}`} onClose={onClose}>
            <OverlayBody>
                <Details machine={machine} kinds={kinds} profiles={profiles} />
                <Separator />
                <Plug machine={machine} machines={machines} devices={devices} />
            </OverlayBody>
            <OverlayDone />
        </FormOverlay>
    );
}

function Details({
    machine,
    kinds,
    profiles,
}: {
    machine: Machine;
    kinds: string[];
    profiles: ProfileOption[];
}) {
    const id = `machine-${machine.id}`;

    return (
        <OverlayPart
            form={routes.update.form(machine.id)}
            save="Save"
            saving="Saving…"
        >
            {({ errors }) => (
                <>
                    <Field
                        id={`${id}-name`}
                        name="name"
                        label="Name"
                        defaultValue={machine.name}
                        autoComplete="off"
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
                    <KindAndProfile
                        id={id}
                        machine={machine}
                        kinds={kinds}
                        profiles={profiles}
                        kindHint="A machine set up as the wrong kind is counted by the wrong rules."
                        profileHint="A change applies from the next cycle; a running cycle keeps its profile."
                        errors={errors}
                    />
                </>
            )}
        </OverlayPart>
    );
}

/** What the machine is, and the profile that detects its cycles: one of those for its kind. */
function KindAndProfile({
    id,
    machine,
    kinds,
    profiles,
    kindHint,
    profileHint,
    errors,
}: {
    id: string;
    machine?: Machine;
    kinds: string[];
    profiles: ProfileOption[];
    kindHint?: string;
    profileHint: string;
    errors: FormErrors;
}) {
    const { labels } = usePage<SharedProps>().props;
    const [kind, setKind] = useState(machine?.kind ?? kinds[0] ?? '');
    const options = profiles.filter((p) => p.kind === kind);
    const general = options.find((p) => p.key === `general-${kind}`);

    return (
        <>
            <Field
                id={`${id}-kind`}
                label="Kind"
                hint={kindHint}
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
            <Field
                id={`${id}-profile`}
                label="Cycle profile"
                hint={profileHint}
                error={errors.profile_id}
            >
                <Choice
                    key={kind}
                    id={`${id}-profile`}
                    name="profile_id"
                    defaultValue={
                        kind === machine?.kind
                            ? machine.profile_id
                            : general?.id
                    }
                    aria-invalid={errors.profile_id ? true : undefined}
                    options={options.map((p) => ({
                        value: p.id,
                        label: profileLabel(p, profiles),
                    }))}
                />
            </Field>
        </>
    );
}

/**
 * The machine's plug. A plug that another machine holds is moved (`move`) only after a yes; sent
 * without it, the server names the holder instead (005 AS3-3).
 */
function Plug({
    machine,
    machines,
    devices,
}: {
    machine: Machine;
    machines: Machine[];
    devices: MachinePlug[];
}) {
    const now = machine.device_id ?? '';
    const [choice, setChoice] = useState(now);
    const id = `machine-${machine.id}-plug`;
    const holderOf = (plug?: MachinePlug) =>
        machines.find((m) => m.id !== machine.id && m.id === plug?.machine_id);
    const holder = holderOf(devices.find((d) => d.id === choice));
    const save = choice === '' ? 'Take the plug off' : 'Put this plug on';

    return (
        <OverlayPart
            form={{
                ...machinePlugs.update.form(machine.id),
                transform: () => ({
                    device_id: choice || null,
                    move: holder !== undefined,
                }),
            }}
            save={holder ? 'Move the plug here' : save}
            saving={holder ? 'Moving…' : 'Saving…'}
            unchanged={choice === now}
            ask={
                holder && {
                    title: `Move this plug to ${machine.name}?`,
                    description: `It is on ${holder.name} now. ${holder.name} will have no plug and stops recording until you give it one.`,
                    yes: 'Move the plug',
                }
            }
        >
            {({ errors }) => (
                <Field id={id} label="Plug" error={errors.device_id}>
                    <Choice
                        id={id}
                        name="device_id"
                        value={choice}
                        onValueChange={setChoice}
                        aria-invalid={errors.device_id ? true : undefined}
                        options={[
                            { value: '', label: 'No plug' },
                            ...devices.map((d) => ({
                                value: d.id,
                                label: plugLabel(d, machine, holderOf(d)),
                            })),
                        ]}
                    />
                </Field>
            )}
        </OverlayPart>
    );
}

/** A plug by its MAC, where it is unless that is this machine, and whether it is disabled. */
function plugLabel(plug: MachinePlug, here: Machine, holder?: Machine): string {
    const elsewhere = holder ? ` — on ${holder.name}` : ' — on no machine';

    return [
        plug.mac,
        plug.machine_id !== here.id && elsewhere,
        !plug.enabled && ' (disabled)',
    ]
        .filter(Boolean)
        .join('');
}
