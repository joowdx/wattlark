import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';
import type { UnassignedMeter } from '@/components/UnassignedMeters';
import { meterStateText, useLabels } from '@/lib/labels';
import { wattsText } from '@/lib/power';
import { machineChannels } from '@/lib/routes';
import type { StatusMachine } from '@/types/status';

/** What the form was opened from: a machine, or a meter on none. */
export type Fitting = { machineId?: string; meterId?: string };

/** Puts one of the unassigned meters on a machine, over Status (019 R15). */
export default function FitMeter({
    from,
    meters,
    machines,
    onClose,
}: {
    from: Fitting;
    /** Those still on no machine, with what they read now. */
    meters: UnassignedMeter[];
    machines: StatusMachine[];
    onClose: () => void;
}) {
    const labels = useLabels();
    const inOrder = [
        ...machines.filter((m) => !m.meter),
        ...machines.filter((m) => m.meter),
    ];
    const [meterId, setMeterId] = useState<string | undefined>(
        from.meterId ?? meters[0]?.id,
    );
    const [machineId, setMachineId] = useState(from.machineId ?? inOrder[0].id);
    const [replaced, setReplaced] = useState(0);
    // Either may be gone since it was chosen: another meter or machine takes its place.
    const meter = meters.find((p) => p.id === meterId) ?? meters[0];
    const machine = inOrder.find((m) => m.id === machineId) ?? inOrder[0];

    if (meter?.id !== meterId || machine.id !== machineId) {
        setMeterId(meter?.id);
        setMachineId(machine.id);
        setReplaced(replaced + 1);
    }

    return (
        <FormOverlay title="Fit a meter" onClose={onClose}>
            <OverlayForm
                form={machineChannels.update.form(machine.id)}
                save="Fit the meter"
                saving="Fitting…"
                unchanged={!meter}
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
                                value={meter?.channel_id ?? ''}
                                onValueChange={(channel) =>
                                    setMeterId(
                                        meters.find(
                                            (p) => p.channel_id === channel,
                                        )?.id,
                                    )
                                }
                                aria-invalid={
                                    errors.channel_id ? true : undefined
                                }
                                aria-describedby={
                                    errors.channel_id
                                        ? 'fit-meter-error fit-meter-hint'
                                        : 'fit-meter-hint'
                                }
                                options={meters.map((p) => ({
                                    value: p.channel_id ?? '',
                                    label: [
                                        p.model,
                                        p.mac.slice(-5),
                                        p.reading
                                            ? wattsText(p.reading.power_w)
                                            : meterStateText(labels, p),
                                    ]
                                        .filter(Boolean)
                                        .join(' · '),
                                }))}
                            />
                        </Field>
                        <Field
                            id="fit-machine"
                            label="Machine"
                            hint={
                                machine.meter &&
                                `The meter on ${machine.name} now comes off and is listed as unassigned.`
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
