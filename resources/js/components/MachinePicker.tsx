import { useState } from 'react';
import MachineStatusBadge from '@/components/MachineStatusBadge';
import { MachinePicture } from '@/components/Picture';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { orderText, pickable } from '@/lib/queue';
import type { OrderRow as Order, Others, QueueMachine, RunKind } from '@/types';

/**
 * The machines of one kind, the free ones first. One that holds another order can be picked too,
 * once it is said what happened to those clothes (014 AS2-7).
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
    asks = true,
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
    /** Whether to ask about the clothes of another order in it. */
    asks?: boolean;
    onPick: (machine: QueueMachine, others?: Others) => void;
    onBack: () => void;
}) {
    const [chosen, setChosen] = useState<string>();
    const othersIn = (machine: QueueMachine) =>
        orders.filter(
            (o) => o.id !== order.id && machine.orders.includes(o.id),
        );
    const picked = machines.find((m) => m.id === chosen);
    const inside = picked ? othersIn(picked) : [];
    const back = (go: () => void) => (
        <Button variant="outline" disabled={disabled} onClick={go}>
            Back
        </Button>
    );

    if (picked && inside.length > 0) {
        return (
            <SheetView title={holding(inside, picked)}>
                <div className="flex flex-col gap-2">
                    <Button
                        className="h-auto whitespace-normal"
                        disabled={disabled}
                        onClick={() => onPick(picked, 'taken_out')}
                    >
                        {whose(inside)} clothes were taken out
                    </Button>
                    <Button
                        variant="secondary"
                        disabled={disabled}
                        onClick={() => onPick(picked, 'together')}
                    >
                        {inside.length > 1 ? 'All are in it' : 'Both are in it'}
                    </Button>
                    {back(() => setChosen(undefined))}
                </div>
            </SheetView>
        );
    }

    const listed = pickable(machines, kind);

    return (
        <SheetView title={title}>
            {listed.length === 0 && (
                <p className="text-muted-foreground">
                    The shop has no {kind} in use.
                </p>
            )}
            <ul className="flex flex-col gap-2">
                {listed.map((machine) => (
                    <li key={machine.id}>
                        <Button
                            variant="secondary"
                            data-machine={machine.name}
                            disabled={disabled}
                            className="h-auto w-full justify-start gap-4 px-3 py-2.5 text-left whitespace-normal"
                            onClick={() => {
                                if (asks && othersIn(machine).length > 0) {
                                    setChosen(machine.id);
                                } else {
                                    onPick(machine);
                                }
                            }}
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
                ))}
            </ul>
            <div>{back(onBack)}</div>
        </SheetView>
    );
}

function holding(inside: Order[], { name }: QueueMachine): string {
    const who = inside.map(orderText).join(' and ');

    return `${who} ${inside.length > 1 ? 'are' : 'is'} in ${name}.`;
}

function whose(inside: Order[]): string {
    if (inside.length > 1) {
        return 'Their';
    }

    const [{ name, number }] = inside;

    return name ? `${name}'s` : `Order ${number}'s`;
}
