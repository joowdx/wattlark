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
import { channelText } from '@/lib/meters';
import { wattsText } from '@/lib/power';
import { profileLabel } from '@/lib/profiles';
import { machineChannels, machines as routes } from '@/lib/routes';
import type { Machine, ProfileOption, SharedProps } from '@/types';

/** A channel of a meter, as a machine can be put on it. */
export type MachineChannel = {
    channel_id: string;
    /** Its number, from 1, and how many the meter has. */
    channel: number;
    channels: number;
    mac: string;
    maker: string;
    model: string;
    /** What it reads now. */
    power_w: number | null;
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

/** A machine's details and its meter, over the page. Each is saved by itself (016 AS4-2). */
export function EditMachine({
    machine,
    machines,
    meters,
    kinds,
    profiles,
    onClose,
}: {
    machine: Machine;
    machines: Machine[];
    meters: MachineChannel[];
    kinds: string[];
    profiles: ProfileOption[];
    onClose: () => void;
}) {
    return (
        <FormOverlay title={`Edit ${machine.name}`} onClose={onClose}>
            <OverlayBody>
                <Details machine={machine} kinds={kinds} profiles={profiles} />
                <Separator />
                <Meter machine={machine} machines={machines} meters={meters} />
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
 * The machine's meter. A meter that another machine holds is moved (`move`) only after a yes; sent
 * without it, the server names the holder instead (005 AS3-3).
 */
function Meter({
    machine,
    machines,
    meters,
}: {
    machine: Machine;
    machines: Machine[];
    meters: MachineChannel[];
}) {
    const now = machine.channel_id ?? '';
    const [choice, setChoice] = useState(now);
    const id = `machine-${machine.id}-meter`;
    const holderOf = (meter?: MachineChannel) =>
        machines.find((m) => m.id !== machine.id && m.id === meter?.machine_id);
    const chosen = meters.find((d) => d.channel_id === choice);
    const holder = holderOf(chosen);
    const one = chosen && chosen.channels > 1; // One of several, not the whole meter.
    const save = choice === '' ? 'Take the meter off' : 'Put this meter on';

    return (
        <OverlayPart
            form={{
                ...machineChannels.update.form(machine.id),
                transform: () => ({
                    channel_id: choice || null,
                    move: holder !== undefined,
                }),
            }}
            save={
                holder ? (one ? 'Move it here' : 'Move the meter here') : save
            }
            saving={holder ? 'Moving…' : 'Saving…'}
            unchanged={choice === now}
            ask={
                holder && {
                    title: `Move ${one ? channelText(chosen) : 'this meter'} to ${machine.name}?`,
                    description: `It is on ${holder.name} now. ${holder.name} will have no meter and stops recording until you give it one.`,
                    yes: one ? 'Move it' : 'Move the meter',
                }
            }
        >
            {({ errors }) => (
                <Field id={id} label="Meter" error={errors.channel_id}>
                    <Choice
                        id={id}
                        name="channel_id"
                        value={choice}
                        onValueChange={setChoice}
                        aria-invalid={errors.channel_id ? true : undefined}
                        aria-describedby={
                            errors.channel_id ? `${id}-error` : undefined
                        }
                        options={[
                            { value: '', label: 'No meter' },
                            ...freeFirst(meters, machine.id).map((d) => ({
                                value: d.channel_id,
                                label: meterLabel(d, holderOf(d)),
                            })),
                        ]}
                    />
                </Field>
            )}
        </OverlayPart>
    );
}

/** The channel of this machine and the free ones, then those that measure another. */
const freeFirst = (channels: MachineChannel[], machineId: string) => {
    const isFree = (c: MachineChannel) =>
        c.machine_id === null || c.machine_id === machineId;

    return [...channels.filter(isFree), ...channels.filter((c) => !isFree(c))];
};

/** Maker, model and power now, with its number when there are several, and the machine it measures. */
const meterLabel = (channel: MachineChannel, holder?: Machine) =>
    [
        channelText(channel),
        channel.power_w !== null && wattsText(channel.power_w),
        !channel.enabled && 'Disabled',
        holder?.name,
    ]
        .filter(Boolean)
        .join(' · ');
