import type { Machine, MeterChannel, MeterRow } from '@/types';

// How the pages name a meter, its channels and what is on them.

type Model = { maker: string; model: string | null };

/** Maker and model, or the maker alone while the model is not known. */
export const modelText = ({ maker, model }: Model) =>
    [maker, model].filter(Boolean).join(' ');

/** A channel by its meter; it has a number only when the meter has several (022 AS4-5). */
export const channelText = (
    meter: Model & { channel: number; channels: number },
) =>
    meter.channels > 1
        ? `${modelText(meter)} · Channel ${meter.channel}`
        : modelText(meter);

/** "Washer 1, Washer 2 and Dryer 1" */
export const namesText = (names: string[]) =>
    new Intl.ListFormat('en-GB').format(names);

type Fitted = { meter: MeterRow; channel: MeterChannel };

/** What measures a machine now. */
export const fittingOf = (
    meters: MeterRow[],
    machineId: string,
): Fitted | undefined =>
    meters
        .flatMap((meter) =>
            meter.channels.map((channel) => ({ meter, channel })),
        )
        .find(({ channel }) => channel.machine_id === machineId);

/** The names of the machines on these meters. */
export const namesOn = (meters: MeterRow[], machines: Machine[]) =>
    meters
        .flatMap((meter) => meter.channels)
        .flatMap(({ machine_id }) =>
            machines.filter((m) => m.id === machine_id).map((m) => m.name),
        );

/** Asked before a machine leaves the meter it is on; nothing to ask when none does. */
export function moveQuestion(
    meters: MeterRow[],
    chosen: Machine[],
    here: string[] = [],
    to = 'this meter',
) {
    const moved = chosen.flatMap((machine) => {
        const from = fittingOf(meters, machine.id);

        return from && !here.includes(from.channel.id)
            ? [{ name: machine.name, from: fittedText(from) }]
            : [];
    });

    if (moved.length === 0) {
        return undefined;
    }

    const names = namesText(moved.map(({ name }) => name));

    return {
        title: `Move ${names} to ${to}?`,
        description: moved
            .map(({ name, from }) => `${name} is on ${from} now.`)
            .concat(`From then on ${to} tells when it runs.`)
            .join(' '),
        yes: moved.length === 1 ? 'Move the machine' : 'Move the machines',
    };
}

export const fittedText = ({ meter, channel }: Fitted) =>
    channelText({
        ...meter,
        channel: channel.number,
        channels: meter.channels.length,
    });
