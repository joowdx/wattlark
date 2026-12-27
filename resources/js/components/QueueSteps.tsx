import { Undo2 } from 'lucide-react';
import { useId } from 'react';
import ThingPicture from '@/components/ThingPicture';
import { Button } from '@/components/ui/button';
import { thingName, thingsOf } from '@/lib/orderThings';
import type { OrderThing } from '@/lib/orderThings';
import {
    clockText,
    markOf,
    nextStep,
    stepAt,
    stepName,
    stepsInUse,
} from '@/lib/queueParts';
import { momentText } from '@/lib/queue';
import { cn } from '@/lib/utils';
import type { OrderRow, Queue, StepSent } from '@/types';

/** What an order has in one queue: how far it is, and the next step and the way back of each (AS3-9). */
export default function QueueSteps({
    order,
    queue,
    now,
    tz,
    disabled,
    onStep,
}: {
    order: OrderRow;
    queue: Queue;
    now: number;
    tz: string;
    disabled: boolean;
    onStep: (step: StepSent) => void;
}) {
    const id = useId();
    const things = thingsOf(order).filter((t) => t.part === queue.id);
    const steps = [
        ...stepsInUse(queue),
        { id: 'ready', name: 'Ready' },
        { id: 'released', name: 'Released' },
    ];
    const isLong = steps.length > 5;
    const count = (step: string) =>
        things.filter(
            (t) => (t.released ? 'released' : stepAt(queue, t.step)) === step,
        ).length;

    return (
        <section aria-labelledby={id} className="flex flex-col gap-3">
            <h3 id={id} className="font-bold wrap-anywhere">
                {queue.name}
            </h3>
            <ol
                aria-label={`Steps of ${queue.name}`}
                className="grid gap-1.5 text-sm"
                style={{
                    gridTemplateColumns: `repeat(${steps.length}, minmax(0, 1fr))`,
                }}
            >
                {steps.map((step) => {
                    const here = count(step.id);

                    return (
                        <li
                            key={step.id}
                            aria-current={here > 0 ? 'step' : undefined}
                            className={cn(
                                'border-t-4 pt-1.5',
                                here > 0
                                    ? 'border-primary font-bold'
                                    : 'text-muted-foreground',
                                isLong && here === 0 && 'max-sm:*:sr-only',
                            )}
                        >
                            <span
                                className={
                                    isLong && here > 0
                                        ? 'max-sm:whitespace-nowrap'
                                        : 'wrap-anywhere'
                                }
                            >
                                {step.name}
                                {here > 0 && things.length > 1 && (
                                    <span
                                        className={
                                            isLong
                                                ? 'max-sm:inline sm:block'
                                                : 'block'
                                        }
                                    >
                                        {' '}
                                        {here}
                                    </span>
                                )}
                            </span>
                        </li>
                    );
                })}
            </ol>
            <ul aria-label={`In ${queue.name}`} className="flex flex-col gap-4">
                {things.map((thing) => (
                    <li
                        key={thing.key}
                        className={cn(
                            'flex items-center gap-3',
                            thing.released && 'text-muted-foreground',
                        )}
                    >
                        <ThingPicture things={[thing]} size={44} />
                        <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-2">
                            <div className="min-w-32 flex-1">
                                <p className="font-semibold wrap-anywhere">
                                    {thingName(thing)}
                                </p>
                                {thing.with && (
                                    <p className="text-sm wrap-anywhere">
                                        {thing.with}
                                    </p>
                                )}
                                <p className="text-sm wrap-anywhere text-muted-foreground">
                                    {standsText(order, thing, queue, now, tz)}
                                </p>
                            </div>
                            {!thing.released && !order.released && (
                                <ThingButtons
                                    thing={thing}
                                    queue={queue}
                                    named={things.length > 1}
                                    disabled={disabled}
                                    onStep={onStep}
                                />
                            )}
                        </div>
                    </li>
                ))}
            </ul>
        </section>
    );
}

function ThingButtons({
    thing,
    queue,
    named,
    disabled,
    onStep,
}: {
    thing: OrderThing;
    queue: Queue;
    /** Several things have the same buttons; each says which it is for. */
    named: boolean;
    disabled: boolean;
    onStep: (step: StepSent) => void;
}) {
    const next = nextStep(queue, thing.step);
    const { undoes_next: undoes } = thing;
    const undo = `Undo ${thing.step_name}`;
    const said = (text: string) =>
        named ? `${text}, ${thingName(thing)}` : text;

    if (!next && !undoes) {
        return null;
    }

    return (
        <div className="ml-auto flex max-w-full items-center justify-end gap-2">
            {undoes && (
                <Button
                    size="icon"
                    variant="secondary"
                    aria-label={said(undo)}
                    title={undo}
                    disabled={disabled}
                    onClick={() =>
                        onStep({ step: 'undo', undoes, things: thing.things })
                    }
                >
                    <Undo2 />
                </Button>
            )}
            {next && (
                <Button
                    size="sm"
                    className="h-auto min-h-11 min-w-24 shrink whitespace-normal"
                    aria-label={said(next.text)}
                    disabled={disabled}
                    onClick={() =>
                        onStep(markOf(queue, thing.step, next, [thing]))
                    }
                >
                    {next.text}
                </Button>
            )}
        </div>
    );
}

/** `Cleaning since 1:30 PM, by Jun`, under the name that the step had then. */
function standsText(
    order: OrderRow,
    thing: OrderThing,
    queue: Queue,
    now: number,
    tz: string,
): string {
    const release = order.releases.find(({ id }) => id === thing.released);

    if (release) {
        return `Released ${momentText(release.ms, now, tz)}, by ${release.by}`;
    }

    const name = thing.step_name || stepName(thing, [queue]);
    const by = thing.by && `by ${thing.by}`;

    return [`${name} since ${clockText(thing.since_ms, now, tz)}`, by]
        .filter(Boolean)
        .join(', ');
}
