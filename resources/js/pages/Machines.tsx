import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import Empty from '@/components/Empty';
import { AddMachine, EditMachine } from '@/components/MachineForm';
import type { MachinePlug } from '@/components/MachineForm';
import Mosaic from '@/components/Mosaic';
import PageHeader from '@/components/PageHeader';
import Picture from '@/components/Picture';
import Row from '@/components/Row';
import SetupTabs from '@/components/SetupTabs';
import { Button } from '@/components/ui/button';
import { profileLabel } from '@/lib/profiles';
import { cn } from '@/lib/utils';
import type { ItemKind, Machine, ProfileOption, SharedProps } from '@/types';

const ADD = 'Add machine';

/** Machines of the shop in floor order: add, rename, take out of use, put a plug on (005 AS3-1 to AS3-3). */
export default function Machines({
    machines,
    devices,
    kinds,
    profiles,
}: {
    machines: Machine[];
    devices: MachinePlug[];
    kinds: string[];
    profiles: ProfileOption[];
}) {
    const { currentShop } = usePage<SharedProps>().props;
    const shopId = currentShop!.id;
    /** The form over the page: for a new machine, or for the one with this id. */
    const [open, setOpen] = useState<'add' | { edit: string } | null>(null);
    const add = () => setOpen('add');
    const close = () => setOpen(null);
    const edited =
        open !== null && open !== 'add'
            ? machines.find((m) => m.id === open.edit)
            : undefined;
    const inUse = machines.filter((m) => m.active);
    const noPlug = inUse.filter((m) => m.device_id === null).length;

    return (
        <>
            <PageHeader
                label="Setup"
                title="Machines"
                picture={
                    machines.length > 0 && (
                        <Mosaic
                            of={machines.map((m) => ({
                                kind: m.kind as ItemKind,
                            }))}
                        />
                    )
                }
            >
                {machines.length === 0
                    ? 'None yet.'
                    : `${inUse.length} in use${noPlug > 0 ? `, ${noPlug} without a plug` : ''}.`}
            </PageHeader>
            <SetupTabs shopId={shopId} current="machines" />
            {machines.length === 0 ? (
                <Empty action={{ label: ADD, onClick: add }}>
                    There are no machines yet. Add each washer and dryer, then
                    put its plug on it.
                </Empty>
            ) : (
                <>
                    <Button data-add className="self-start" onClick={add}>
                        {ADD}
                    </Button>
                    <ul className="flex flex-col gap-3">
                        {machines.map((m) => (
                            <MachineItem
                                key={m.id}
                                machine={m}
                                devices={devices}
                                profiles={profiles}
                                onEdit={() => setOpen({ edit: m.id })}
                            />
                        ))}
                    </ul>
                    <p className="text-sm text-muted-foreground">
                        A machine taken out of use keeps its recorded readings
                        and events.
                    </p>
                </>
            )}
            {open === 'add' && (
                <AddMachine
                    shopId={shopId}
                    kinds={kinds}
                    profiles={profiles}
                    onClose={close}
                />
            )}
            {edited && (
                <EditMachine
                    machine={edited}
                    machines={machines}
                    devices={devices}
                    kinds={kinds}
                    profiles={profiles}
                    onClose={close}
                />
            )}
        </>
    );
}

Machines.layout = { title: 'Machines', section: 'setup', tint: '#333333' };

/** One machine, anchored `#machine-{id}`; Edit opens its form over the page. */
function MachineItem({
    machine,
    devices,
    profiles,
    onEdit,
}: {
    machine: Machine;
    devices: MachinePlug[];
    profiles: ProfileOption[];
    onEdit: () => void;
}) {
    const { labels } = usePage<SharedProps>().props;
    const profile = profiles.find((p) => p.id === machine.profile_id);
    const plug = devices.find((d) => d.id === machine.device_id);
    const state = !machine.active
        ? 'Not in use'
        : !plug
          ? 'No plug'
          : !plug.enabled
            ? 'Plug disabled'
            : 'Plug assigned';

    return (
        <Row
            id={`machine-${machine.id}`}
            data-machine={machine.id}
            picture={
                <Picture
                    kind={machine.kind as ItemKind}
                    dimmed={!machine.active}
                    size={64}
                />
            }
            title={machine.name}
            actions={
                <Button
                    variant="outline"
                    aria-label={`Edit ${machine.name}`}
                    onClick={onEdit}
                >
                    Edit
                </Button>
            }
        >
            <p className="wrap-anywhere tabular-nums">
                {[
                    labels.machine_kinds[machine.kind] ?? machine.kind,
                    plug?.model,
                    plug?.mac,
                    !plug && !machine.active && 'No plug',
                ]
                    .filter(Boolean)
                    .join(' · ')}
            </p>
            <p
                className={cn(
                    !machine.active
                        ? 'font-semibold text-foreground'
                        : !plug && 'font-semibold text-destructive',
                )}
            >
                {state}
            </p>
            {profile && (
                <p data-profile>
                    Detected by {profileLabel(profile, profiles)}
                </p>
            )}
        </Row>
    );
}
