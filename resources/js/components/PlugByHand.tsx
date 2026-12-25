import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import MachineSelect from '@/components/MachineSelect';
import { OverlayForm } from '@/components/OverlayForm';
import { plugs } from '@/lib/routes';
import type { Account, Machine } from '@/types';

/** Adds a plug the scan does not reach, by its MAC address, over the page (019 US3). */
export default function PlugByHand({
    shopId,
    accounts,
    machines,
    drivers,
    onClose,
}: {
    shopId: string;
    accounts: Account[];
    machines: Machine[];
    drivers: string[];
    onClose: () => void;
}) {
    return (
        <FormOverlay title="Add a plug by hand" onClose={onClose}>
            <OverlayForm
                form={plugs.store.form(shopId)}
                save="Add the plug"
                saving="Adding…"
            >
                {({ errors }) => (
                    <>
                        <Field
                            id="plug-mac"
                            name="mac"
                            label="MAC address"
                            hint="Printed on the plug and shown in the Tapo app."
                            autoComplete="off"
                            placeholder="AA:BB:CC:DD:EE:01"
                            error={errors.mac}
                        />
                        <Field
                            id="plug-ip"
                            name="ip"
                            label="IP address (optional)"
                            inputMode="decimal"
                            autoComplete="off"
                            error={errors.ip}
                        />
                        <Field
                            id="plug-driver"
                            label="Plug type"
                            error={errors.driver}
                        >
                            <Choice
                                id="plug-driver"
                                name="driver"
                                aria-invalid={errors.driver ? true : undefined}
                                options={drivers.map((d) => ({
                                    value: d,
                                    label: d,
                                }))}
                            />
                        </Field>
                        <Field
                            id="plug-account"
                            label="Account"
                            error={errors.account_id}
                        >
                            <Choice
                                id="plug-account"
                                name="account_id"
                                aria-invalid={
                                    errors.account_id ? true : undefined
                                }
                                options={accounts.map((a) => ({
                                    value: a.id,
                                    label: a.username,
                                }))}
                            />
                        </Field>
                        <MachineSelect
                            id="plug-machine"
                            machines={machines}
                            error={errors.machine_id}
                        />
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}
