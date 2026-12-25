import { useState } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OnlyForm } from '../plugs/kit';
import type { Machine, Plug } from './data';

export type Fitting = { plug?: Plug; machine?: Machine };

const hasNone = (m: Machine) => m.status.code === 'no_plug';

/** Puts a plug on a machine, opened from either of the two. */
export default function FitPlug({
    from,
    plugs,
    machines,
    onSave,
    onClose,
}: {
    from: Fitting;
    plugs: Plug[];
    machines: Machine[];
    onSave: (plug: Plug, machine: Machine) => void;
    onClose: () => void;
}) {
    const inOrder = [...machines.filter(hasNone), ...machines.filter((m) => !hasNone(m))];
    const [machineId, setMachine] = useState((from.machine ?? inOrder[0]).id);
    const [mac, setPlug] = useState((from.plug ?? plugs[0]).mac);
    const machine = machines.find((m) => m.id === machineId)!;

    return (
        <FormOverlay title="Fit a plug" onClose={onClose}>
            <OnlyForm save="Fit the plug" saving="Fitting…" send={() => onSave(plugs.find((p) => p.mac === mac)!, machine)}>
                {() => (
                    <>
                        <Field id="fit-plug" label="Plug" hint="Not sure which one? Start the machine and see which plug’s power goes up.">
                            <Choice
                                id="fit-plug"
                                name="plug"
                                value={mac}
                                onValueChange={setPlug}
                                options={plugs.map((p) => ({
                                    value: p.mac,
                                    label: `${p.model} · ${p.mac.slice(-5)} · ${p.watts === null ? 'Offline' : `${p.watts} W`}`,
                                }))}
                            />
                        </Field>
                        <Field
                            id="fit-machine"
                            label="Machine"
                            hint={hasNone(machine) ? undefined : `The plug on ${machine.name} now comes off and is listed as unassigned.`}
                        >
                            <Choice
                                id="fit-machine"
                                name="machine"
                                value={machineId}
                                onValueChange={setMachine}
                                options={inOrder.map((m) => ({ value: m.id, label: hasNone(m) ? `${m.name} · no plug` : m.name }))}
                            />
                        </Field>
                    </>
                )}
            </OnlyForm>
        </FormOverlay>
    );
}
