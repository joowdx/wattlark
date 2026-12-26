import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import Empty from '@/components/Empty';
import { AddMachine, EditMachine } from '@/components/MachineForm';
import type { MachineChannel } from '@/components/MachineForm';
import Picture from '@/components/Picture';
import Row from '@/components/Row';
import SetupHeader from '@/components/SetupHeader';
import { Button } from '@/components/ui/button';
import { channelText } from '@/lib/meters';
import { profileLabel } from '@/lib/profiles';
import { canTakeMeter, setupLayout } from '@/lib/setup';
import { cn } from '@/lib/utils';
import type { ItemKind, Machine, ProfileOption, SharedProps } from '@/types';

const ADD = 'Add machine';

/** Machines of the shop in floor order: add, rename, take out of use, put a meter on (005 AS3-1 to AS3-3). */
export default function Machines({
    machines,
    meters,
    kinds,
    profiles,
}: {
    machines: Machine[];
    meters: MachineChannel[];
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
    const noMeter = machines.filter(canTakeMeter).length;

    return (
        <>
            <SetupHeader
                page="machines"
                shopId={shopId}
                now={[
                    `${inUse.length} in use`,
                    noMeter > 0 && `${noMeter} without a meter`,
                ]}
            />
            {machines.length === 0 ? (
                <Empty action={{ label: ADD, onClick: add }}>
                    There are no machines yet. Add each washer and dryer, then
                    put its meter on it.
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
                                meters={meters}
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
                    meters={meters}
                    kinds={kinds}
                    profiles={profiles}
                    onClose={close}
                />
            )}
        </>
    );
}

Machines.layout = setupLayout('machines');

/** One machine, anchored `#machine-{id}`; Edit opens its form over the page. */
function MachineItem({
    machine,
    meters,
    profiles,
    onEdit,
}: {
    machine: Machine;
    meters: MachineChannel[];
    profiles: ProfileOption[];
    onEdit: () => void;
}) {
    const { labels } = usePage<SharedProps>().props;
    const profile = profiles.find((p) => p.id === machine.profile_id);
    const meter = meters.find((d) => d.channel_id === machine.channel_id);
    const state = !machine.active
        ? 'Not in use'
        : !meter
          ? 'No meter'
          : !meter.enabled
            ? 'Meter disabled'
            : 'Has a meter';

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
                    meter && channelText(meter),
                    meter?.mac,
                    !meter && !machine.active && 'No meter',
                ]
                    .filter(Boolean)
                    .join(' · ')}
            </p>
            <p
                className={cn(
                    !machine.active
                        ? 'font-semibold text-foreground'
                        : !meter && 'font-semibold text-destructive',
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
