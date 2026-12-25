import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import MachineSelect from '@/components/MachineSelect';
import { OverlayForm } from '@/components/OverlayForm';
import { meters } from '@/lib/routes';
import type { Account, Machine } from '@/types';

/** Adds a meter the scan does not reach, by its MAC address, over the page (019 US3). */
export default function MeterByHand({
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
        <FormOverlay title="Add a meter by hand" onClose={onClose}>
            <OverlayForm
                form={meters.store.form(shopId)}
                save="Add the meter"
                saving="Adding…"
            >
                {({ errors }) => (
                    <>
                        <Field
                            id="meter-mac"
                            name="mac"
                            label="MAC address"
                            hint="Printed on the meter and shown in the Tapo app."
                            autoComplete="off"
                            placeholder="AA:BB:CC:DD:EE:01"
                            error={errors.mac}
                        />
                        <Field
                            id="meter-ip"
                            name="ip"
                            label="IP address (optional)"
                            inputMode="decimal"
                            autoComplete="off"
                            error={errors.ip}
                        />
                        <Field
                            id="meter-driver"
                            label="Meter type"
                            error={errors.driver}
                        >
                            <Choice
                                id="meter-driver"
                                name="driver"
                                aria-invalid={errors.driver ? true : undefined}
                                options={drivers.map((d) => ({
                                    value: d,
                                    label: d,
                                }))}
                            />
                        </Field>
                        <Field
                            id="meter-account"
                            label="Account"
                            error={errors.account_id}
                        >
                            <Choice
                                id="meter-account"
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
                            id="meter-machine"
                            machines={machines}
                            error={errors.machine_id}
                        />
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}
