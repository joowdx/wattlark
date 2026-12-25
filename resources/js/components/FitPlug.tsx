import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';
import type { UnassignedPlug } from '@/components/UnassignedPlugs';
import { plugStateText, useLabels } from '@/lib/labels';
import { wattsText } from '@/lib/power';
import { machinePlugs } from '@/lib/routes';
import type { StatusMachine } from '@/types/status';

/** What the form was opened from: a machine, or a plug on none. */
export type Fitting = { machineId?: string; plugId?: string };

/** Puts one of the unassigned plugs on a machine, over Status (019 R15). */
export default function FitPlug({
    from,
    plugs,
    machines,
    onClose,
}: {
    from: Fitting;
    /** Those still on no machine, with what they read now. */
    plugs: UnassignedPlug[];
    machines: StatusMachine[];
    onClose: () => void;
}) {
    const labels = useLabels();
    const inOrder = [
        ...machines.filter((m) => !m.device),
        ...machines.filter((m) => m.device),
    ];
    const [plugId, setPlugId] = useState(from.plugId ?? plugs[0]?.id);
    const [machineId, setMachineId] = useState(from.machineId ?? inOrder[0].id);
    const [replaced, setReplaced] = useState(0);
    // Either may be gone since it was chosen: another plug or machine takes its place.
    const plug = plugs.find((p) => p.id === plugId) ?? plugs[0];
    const machine = inOrder.find((m) => m.id === machineId) ?? inOrder[0];

    if (plug?.id !== plugId || machine.id !== machineId) {
        setPlugId(plug?.id);
        setMachineId(machine.id);
        setReplaced(replaced + 1);
    }

    return (
        <FormOverlay title="Fit a plug" onClose={onClose}>
            <OverlayForm
                form={machinePlugs.update.form(machine.id)}
                save="Fit the plug"
                saving="Fitting…"
                unchanged={!plug}
                replaced={replaced}
            >
                {({ errors }) => (
                    <>
                        <Field
                            id="fit-plug"
                            label="Plug"
                            error={errors.device_id}
                            hint="Not sure which one? Start the machine and see which plug's power goes up."
                        >
                            <Choice
                                id="fit-plug"
                                name="device_id"
                                value={plug?.id ?? ''}
                                onValueChange={setPlugId}
                                aria-invalid={
                                    errors.device_id ? true : undefined
                                }
                                aria-describedby={
                                    errors.device_id
                                        ? 'fit-plug-error fit-plug-hint'
                                        : 'fit-plug-hint'
                                }
                                options={plugs.map((p) => ({
                                    value: p.id,
                                    label: [
                                        p.model,
                                        p.mac.slice(-5),
                                        p.reading
                                            ? wattsText(p.reading.power_w)
                                            : plugStateText(labels, p),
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
                                machine.device &&
                                `The plug on ${machine.name} now comes off and is listed as unassigned.`
                            }
                        >
                            <Choice
                                id="fit-machine"
                                name="machine_id"
                                value={machine.id}
                                onValueChange={setMachineId}
                                aria-describedby={
                                    machine.device
                                        ? 'fit-machine-hint'
                                        : undefined
                                }
                                options={inOrder.map((m) => ({
                                    value: m.id,
                                    label: m.device
                                        ? m.name
                                        : `${m.name} · no plug`,
                                }))}
                            />
                        </Field>
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}
