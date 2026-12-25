import { useId } from 'react';
import MachineQuestion from '@/components/MachineQuestion';
import MachineStatusBadge from '@/components/MachineStatusBadge';
import { MachinePicture } from '@/components/Picture';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { orderText, pickable } from '@/lib/queue';
import type { OrderRow as Order, QueueMachine, RunKind, Said } from '@/types';

/** A picked machine that something must be said about, and whether that is because it runs. */
export type Doubt = { machine_id: string; running: boolean };

/**
 * The machines of one kind, the free ones first and the running ones apart. One that runs or holds
 * another order can be picked too, once it is said what happened (017 US1, 014 AS2-7).
 */
export default function MachinePicker({
    title,
    kind,
    machines,
    orders,
    order,
    now,
    tz,
    disabled,
    doubt,
    onDoubt,
    onPick,
    onBack,
}: {
    title: string;
    kind: RunKind;
    machines: QueueMachine[];
    orders: Order[];
    /** The one that goes in. */
    order: Order;
    now: number;
    tz: string;
    disabled: boolean;
    /** The question that is open. */
    doubt?: Doubt;
    /** Opens a question, or closes it. Without it nothing is asked: the order is no longer there. */
    onDoubt?: (doubt?: Doubt) => void;
    onPick: (machine: QueueMachine, said?: Said) => void;
    onBack: () => void;
}) {
    const runningId = useId();
    const othersIn = (machine: QueueMachine) =>
        orders.filter(
            (o) => o.id !== order.id && machine.orders.includes(o.id),
        );
    const picked = machines.find((m) => m.id === doubt?.machine_id);
    const inside = picked ? othersIn(picked) : [];

    if (doubt && picked && (doubt.running || inside.length > 0)) {
        return (
            <MachineQuestion
                machine={picked}
                inside={inside}
                running={doubt.running}
                disabled={disabled}
                onSaid={(said) => onPick(picked, said)}
                onBack={() => onDoubt?.()}
            />
        );
    }

    const pick = (machine: QueueMachine) => {
        const running = machine.status.code === 'running';

        if (onDoubt && (running || othersIn(machine).length > 0)) {
            onDoubt({ machine_id: machine.id, running });
        } else {
            onPick(machine);
        }
    };
    const row = (machine: QueueMachine) => (
        <li key={machine.id}>
            <Button
                variant="secondary"
                data-machine={machine.name}
                disabled={disabled}
                className="h-auto w-full justify-start gap-4 bg-white/8 px-3 py-2.5 text-left whitespace-normal hover:bg-white/13"
                onClick={() => pick(machine)}
            >
                <MachinePicture
                    kind={machine.kind}
                    status={machine.status}
                    size={44}
                />
                <span className="flex min-w-0 flex-1 flex-col items-start">
                    <span className="font-semibold wrap-anywhere">
                        {machine.name}
                    </span>
                    <MachineStatusBadge
                        status={machine.status}
                        nowMs={now}
                        tz={tz}
                    />
                </span>
                <span className="text-sm wrap-anywhere">
                    {othersIn(machine).map(orderText).join(', ')}
                </span>
            </Button>
        </li>
    );
    const { still, running, noneFree } = pickable(machines, kind);

    return (
        <SheetView title={title}>
            {still.length + running.length === 0 && (
                <p className="text-muted-foreground">
                    The shop has no {kind} in use.
                </p>
            )}
            {onDoubt && noneFree && (
                <p className="text-muted-foreground">No {kind} is free.</p>
            )}
            {still.length > 0 && (
                <ul className="flex flex-col gap-2">{still.map(row)}</ul>
            )}
            {running.length > 0 && (
                <section className="flex flex-col gap-2">
                    <h4 id={runningId} className="font-bold">
                        Running
                    </h4>
                    <ul
                        aria-labelledby={runningId}
                        className="flex flex-col gap-2"
                    >
                        {running.map(row)}
                    </ul>
                </section>
            )}
            <div>
                <Button variant="outline" disabled={disabled} onClick={onBack}>
                    Back
                </Button>
            </div>
        </SheetView>
    );
}
