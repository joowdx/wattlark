import { useRef, useState } from 'react';
import MachineSelect from '@/components/MachineSelect';
import { OverlayForm, OverlayPart } from '@/components/OverlayForm';
import { Button } from '@/components/ui/button';
import type { PowerNow } from '@/hooks/usePowerNow';
import { moveQuestion } from '@/lib/meters';
import { wattsText } from '@/lib/power';
import { meterChannels } from '@/lib/routes';
import type { Machine, MeterChannel, MeterRow } from '@/types';

type Around = {
    meter: MeterRow;
    meters: MeterRow[];
    machines: Machine[];
    power: PowerNow;
};

const powerText = (watts: number | null) =>
    watts === null ? 'No reading' : wattsText(watts);

/** The third part of Add meter: a machine for each channel of a new meter with several. */
export default function MeterChannels({
    meter,
    meters,
    machines,
    power,
    onDone,
}: Around & { onDone: () => void }) {
    const [chosen, setChosen] = useState<Record<string, string>>(() =>
        Object.fromEntries(
            meter.channels.map((c) => [c.id, c.machine_id ?? '']),
        ),
    );
    const others = (id: string) =>
        Object.entries(chosen).flatMap(([channel, machine]) =>
            channel !== id && machine ? [machine] : [],
        );
    const ask = moveQuestion(
        meters,
        machines.filter((m) => Object.values(chosen).includes(m.id)),
        meter.channels.map((c) => c.id),
    );

    return (
        <OverlayForm
            form={{
                ...meterChannels.update.form(meter.id),
                transform: () => ({
                    channels: meter.channels.map(({ id }) => ({
                        id,
                        machine_id: chosen[id] || null,
                    })),
                    move: ask !== undefined,
                }),
            }}
            save="Done"
            saving="Saving…"
            ask={ask}
            onSaved={onDone}
            back={{ label: 'Later', onClick: onDone }}
        >
            {({ errors }) => (
                <>
                    <p className="text-muted-foreground">
                        Turn a machine on to see which one it is.
                    </p>
                    {meter.channels.map(({ id, number, machine_id }, i) => (
                        <MachineSelect
                            key={id}
                            id={`channel-${id}`}
                            label={`Channel ${number}`}
                            none="Free"
                            hint={
                                <span data-power className="tabular-nums">
                                    {powerText(power(id))}
                                </span>
                            }
                            machines={machines}
                            meters={meters}
                            now={machine_id}
                            without={others(id)}
                            value={chosen[id]}
                            onValueChange={(machine) =>
                                setChosen({ ...chosen, [id]: machine })
                            }
                            error={errors[`channels.${i}.machine_id`]}
                        />
                    ))}
                </>
            )}
        </OverlayForm>
    );
}

/** One channel in the details of its meter; it has a number only when there are several. */
export function ChannelPart({
    channel,
    ...around
}: Around & { channel: MeterChannel }) {
    const { meter, machines, power } = around;
    const [changing, setChanging] = useState(false);
    const change = useRef<HTMLButtonElement>(null);
    const several = meter.channels.length > 1;
    const machine = machines.find((m) => m.id === channel.machine_id);
    const label = several ? `Channel ${channel.number}` : 'Machine';
    const none = several ? 'Free' : 'No machine';

    return (
        <section
            aria-label={label}
            data-channel={channel.id}
            className="flex flex-col gap-4"
        >
            <div className="flex items-center justify-between gap-4">
                <div className="min-w-0 text-sm">
                    <p className="text-muted-foreground">{label}</p>
                    <p className="text-base font-semibold wrap-anywhere">
                        {machine?.name ?? none}
                    </p>
                    <p data-power className="tabular-nums">
                        {powerText(power(channel.id))}
                    </p>
                </div>
                <Button
                    ref={change}
                    variant="outline"
                    aria-label={several ? `Change ${label}` : undefined}
                    aria-expanded={changing}
                    onClick={() => setChanging(!changing)}
                >
                    Change
                </Button>
            </div>
            {channel.reversed && (
                <p className="text-sm font-semibold text-warning">
                    This clamp is the wrong way round. Machines are still
                    counted.
                </p>
            )}
            {changing && (
                <ChannelForm
                    {...around}
                    channel={channel}
                    none={none}
                    onSaved={() => {
                        setChanging(false);
                        change.current?.focus();
                    }}
                />
            )}
        </section>
    );
}

function ChannelForm({
    channel: { id, number, machine_id },
    meter,
    meters,
    machines,
    none,
    onSaved,
}: Around & { channel: MeterChannel; none: string; onSaved: () => void }) {
    const now = machine_id ?? '';
    const [chosen, setChosen] = useState(now);
    const ask = moveQuestion(
        meters,
        machines.filter((m) => m.id === chosen),
        [id],
        meter.channels.length > 1 ? `Channel ${number}` : undefined,
    );
    const leaves = machines.find((m) => m.id === now && m.id !== chosen);

    return (
        <OverlayPart
            form={{
                ...meterChannels.update.form(meter.id),
                transform: () => ({
                    channels: [{ id, machine_id: chosen || null }],
                    move: ask !== undefined,
                }),
            }}
            save="Save"
            saving="Saving…"
            unchanged={chosen === now}
            ask={ask}
            onSaved={onSaved}
        >
            {({ errors }) => (
                <MachineSelect
                    id={`channel-${id}`}
                    none={none}
                    machines={machines}
                    meters={meters}
                    now={machine_id}
                    hint={
                        leaves &&
                        `${leaves.name} comes off and is not counted until it has a meter.`
                    }
                    value={chosen}
                    onValueChange={setChosen}
                    error={errors['channels.0.machine_id']}
                />
            )}
        </OverlayPart>
    );
}
