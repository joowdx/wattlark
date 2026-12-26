import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';
import type { FreeChannel } from '@/components/MetersWithoutMachine';
import { meterStateText, useLabels } from '@/lib/labels';
import { channelText } from '@/lib/meters';
import { wattsText } from '@/lib/power';
import { machineChannels } from '@/lib/routes';
import type { StatusMachine } from '@/types/status';

/** What the form was opened from: a machine, or a channel on none. */
export type Fitting = { machineId?: string; channelId?: string };

/** Puts one of the free channels on a machine, over Status (019 R15). */
export default function FitMeter({
    from,
    channels,
    machines,
    onClose,
}: {
    from: Fitting;
    /** Those still on no machine, with what they read now. */
    channels: FreeChannel[];
    machines: StatusMachine[];
    onClose: () => void;
}) {
    const labels = useLabels();
    const inOrder = [
        ...machines.filter((m) => !m.meter),
        ...machines.filter((m) => m.meter),
    ];
    const [channelId, setChannelId] = useState<string | undefined>(
        from.channelId ?? channels[0]?.channel_id,
    );
    const [machineId, setMachineId] = useState(from.machineId ?? inOrder[0].id);
    const [replaced, setReplaced] = useState(0);
    // Either may be gone since it was chosen: another channel or machine takes its place.
    const channel =
        channels.find((c) => c.channel_id === channelId) ?? channels[0];
    const machine = inOrder.find((m) => m.id === machineId) ?? inOrder[0];

    if (channel?.channel_id !== channelId || machine.id !== machineId) {
        setChannelId(channel?.channel_id);
        setMachineId(machine.id);
        setReplaced(replaced + 1);
    }

    return (
        <FormOverlay title="Fit a meter" onClose={onClose}>
            <OverlayForm
                form={machineChannels.update.form(machine.id)}
                save="Fit the meter"
                saving="Fitting…"
                unchanged={!channel}
                replaced={replaced}
            >
                {({ errors }) => (
                    <>
                        <Field
                            id="fit-meter"
                            label="Meter"
                            error={errors.channel_id}
                            hint="Not sure which one? Start the machine and see which meter's power goes up."
                        >
                            <Choice
                                id="fit-meter"
                                name="channel_id"
                                value={channel?.channel_id ?? ''}
                                onValueChange={setChannelId}
                                aria-invalid={
                                    errors.channel_id ? true : undefined
                                }
                                aria-describedby={
                                    errors.channel_id
                                        ? 'fit-meter-error fit-meter-hint'
                                        : 'fit-meter-hint'
                                }
                                options={channels.map((c) => ({
                                    value: c.channel_id,
                                    label: `${channelText(c)} · ${
                                        c.reading
                                            ? wattsText(c.reading.power_w)
                                            : meterStateText(labels, c)
                                    }`,
                                }))}
                            />
                        </Field>
                        <Field
                            id="fit-machine"
                            label="Machine"
                            hint={
                                machine.meter &&
                                `${machine.name} is on ${channelText(machine.meter)} now, which comes off.`
                            }
                        >
                            <Choice
                                id="fit-machine"
                                name="machine_id"
                                value={machine.id}
                                onValueChange={setMachineId}
                                aria-describedby={
                                    machine.meter
                                        ? 'fit-machine-hint'
                                        : undefined
                                }
                                options={inOrder.map((m) => ({
                                    value: m.id,
                                    label: m.meter
                                        ? m.name
                                        : `${m.name} · no meter`,
                                }))}
                            />
                        </Field>
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}
