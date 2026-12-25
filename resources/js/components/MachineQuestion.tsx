import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { orderText } from '@/lib/queue';
import type { OrderRow as Order, QueueMachine, Said } from '@/types';

type Answer = { text: string; said: Said };

/**
 * What must be said before an order goes in a machine that runs (017 US1), or that holds the
 * clothes of another order (014 AS2-7).
 */
export default function MachineQuestion({
    machine,
    inside,
    running,
    disabled,
    onSaid,
    onBack,
}: {
    machine: QueueMachine;
    /** The other orders in it. */
    inside: Order[];
    running: boolean;
    disabled: boolean;
    onSaid: (said: Said) => void;
    onBack: () => void;
}) {
    const [title, first, second] = running
        ? aboutRunning(machine, inside)
        : aboutOthers(machine, inside);

    return (
        <SheetView title={title}>
            <div className="flex flex-col gap-2">
                <Button
                    className="h-auto whitespace-normal"
                    disabled={disabled}
                    onClick={() => onSaid(first.said)}
                >
                    {first.text}
                </Button>
                <Button
                    variant="secondary"
                    className="h-auto whitespace-normal"
                    disabled={disabled}
                    onClick={() => onSaid(second.said)}
                >
                    {second.text}
                </Button>
                <Button variant="outline" disabled={disabled} onClick={onBack}>
                    Back
                </Button>
            </div>
        </SheetView>
    );
}

function aboutRunning(
    { name }: QueueMachine,
    inside: Order[],
): [string, Answer, Answer] {
    if (inside.length === 0) {
        return [
            `${name} is running.`,
            { text: 'They are already in it', said: { running: 'in_it' } },
            { text: 'It has stopped', said: { running: 'stopped' } },
        ];
    }

    const who = inside.map((o) =>
        o.name ? orderText(o) : `order ${o.number}`,
    );

    return [
        `${name} is running with ${who.join(' and ')}.`,
        {
            text: together(inside),
            said: { others: 'together', running: 'in_it' },
        },
        {
            text: `It has stopped, ${whose(inside, 'theirs')} were taken out`,
            said: { others: 'taken_out', running: 'stopped' },
        },
    ];
}

function aboutOthers(
    { name }: QueueMachine,
    inside: Order[],
): [string, Answer, Answer] {
    const who = inside.map(orderText).join(' and ');
    const clothes = `${whose(inside, 'their')} clothes were taken out`;

    return [
        `${who} ${inside.length > 1 ? 'are' : 'is'} in ${name}.`,
        {
            text: clothes.charAt(0).toUpperCase() + clothes.slice(1),
            said: { others: 'taken_out' },
        },
        { text: together(inside), said: { others: 'together' } },
    ];
}

const together = (inside: Order[]) =>
    inside.length > 1 ? 'All are in it' : 'Both are in it';

function whose(inside: Order[], several: string): string {
    if (inside.length > 1) {
        return several;
    }

    const [{ name, number }] = inside;

    return name ? `${name}'s` : `order ${number}'s`;
}
