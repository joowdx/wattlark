import { Button } from '@/components/ui/button';
import { useLabels } from '@/lib/labels';
import { LAUNDRY } from '@/lib/orderThings';
import {
    currentRun,
    isDone,
    loadsOf,
    loadText,
    momentText,
    releaseOfRun,
    runInMachine,
    runOf,
} from '@/lib/queue';
import { isPartOut, statusLines } from '@/lib/queueParts';
import type { Load } from '@/lib/queue';
import type {
    OrderRow as Order,
    QueueMachine,
    RunRow,
    StepSent,
} from '@/types';

/** What has to be asked before a run's step can be sent. */
export type Asked =
    | { ask: 'machine'; step: 'put_in' | 'move'; run: RunRow }
    | { ask: 'not_done'; run: RunRow };

type Does = {
    disabled: boolean;
    onAsk: (asked: Asked) => void;
    onStep: (step: StepSent) => void;
};

/**
 * What the bags of an order's laundry can do next: one main button, or a line with its own button for each when
 * there are several (014 AS2-10).
 */
export default function LoadSteps({
    order,
    machines,
    now,
    tz,
    onPacked,
    ...does
}: Does & {
    order: Order;
    machines: QueueMachine[];
    now: number;
    tz: string;
    onPacked: () => void;
}) {
    const row = { order, part: LAUNDRY, queues: [], here: [] };
    const lines = statusLines(row, machines, useLabels(), now, tz);
    const loads = loadsOf(order);
    const undoes = order.laundry?.undoes_next;
    const ready = order.laundry?.stage === 'ready';
    const done = order.laundry !== null && isDone(order.laundry);
    const outText = ({ wash, dry }: Load) => {
        const run = wash ?? dry;
        const release = run && releaseOfRun(order, run);

        return release
            ? `Released ${momentText(release.ms, now, tz)}, by ${release.by}`
            : null;
    };

    if (isPartOut(order, LAUNDRY)) {
        return <p>{lines[0].shown}</p>;
    }

    return (
        <>
            <ul>
                {lines.map(({ shown }, i) => (
                    // Two washes in one machine read the same.
                    <li key={i}>{shown}</li>
                ))}
            </ul>
            {order.runs
                .filter((run) => run.again && !releaseOfRun(order, run))
                .map((run) => (
                    <StartedAgain
                        key={`${run.kind}${run.no}`}
                        run={run}
                        {...does}
                    />
                ))}
            {done && (
                <Button disabled={does.disabled} onClick={onPacked}>
                    Packed
                </Button>
            )}
            {!ready &&
                (loads.length === 1 ? (
                    <LoadButtons load={loads[0]} main={!done} {...does} />
                ) : (
                    <ul className="flex flex-col divide-y">
                        {loads.map((load) => (
                            <li
                                key={load.no}
                                data-load={load.no}
                                className="flex flex-col gap-2 py-3"
                            >
                                <span className="font-semibold wrap-anywhere">
                                    Load {load.no} · {loadText(load)}
                                </span>
                                <span className="text-sm wrap-anywhere text-muted-foreground">
                                    {outText(load) ?? whereabouts(load)}
                                </span>
                                {outText(load) === null && (
                                    <LoadButtons
                                        load={load}
                                        several
                                        {...does}
                                    />
                                )}
                            </li>
                        ))}
                    </ul>
                ))}
            <div className="flex flex-wrap gap-2 empty:hidden">
                {!ready && !done && (
                    <Button
                        variant="outline"
                        disabled={does.disabled}
                        onClick={onPacked}
                    >
                        Packed
                    </Button>
                )}
                {undoes && (
                    <Button
                        variant="outline"
                        disabled={does.disabled}
                        onClick={() => does.onStep({ step: 'undo', undoes })}
                    >
                        {order.queues.length > 0
                            ? 'Undo last laundry step'
                            : 'Undo last step'}
                    </Button>
                )}
            </div>
        </>
    );
}

function LoadButtons({
    load,
    main = false,
    several = false,
    disabled,
    onAsk,
    onStep,
}: Does & { load: Load; main?: boolean; several?: boolean }) {
    const { inside, waiting } = currentRun(load);
    const next = main ? 'default' : 'secondary';
    const named = (text: string, { item }: RunRow) => ({
        // Several loads have the same buttons; each says which load it is for.
        'aria-label': several
            ? `${text}, ${item}, load ${load.no}`
            : `${text}, ${item}`,
        children: text,
    });

    if (!inside && !waiting) {
        return null;
    }

    return (
        <div className="flex flex-wrap gap-2">
            {waiting && (
                <Button
                    variant={next}
                    disabled={disabled}
                    onClick={() =>
                        onAsk({ ask: 'machine', step: 'put_in', run: waiting })
                    }
                    {...named(`Put in a ${waiting.kind}`, waiting)}
                />
            )}
            {inside && !inside.again && (
                <Button
                    variant={waiting ? 'outline' : next}
                    disabled={disabled}
                    onClick={() =>
                        onStep({ step: 'take_out', run: runOf(inside) })
                    }
                    {...named('Taken out', inside)}
                />
            )}
            {inside && (
                <Button
                    variant="outline"
                    disabled={disabled}
                    onClick={() =>
                        onAsk({ ask: 'machine', step: 'move', run: inside })
                    }
                    {...named(`Wrong ${inside.kind}`, inside)}
                />
            )}
            {waiting && !inside && (
                <Button
                    variant="outline"
                    disabled={disabled}
                    onClick={() => onAsk({ ask: 'not_done', run: waiting })}
                    {...named('Not done', waiting)}
                />
            )}
        </div>
    );
}

/** Its machine works again, so the clothes may be out: nobody marked it (014 AS2-12). */
function StartedAgain({
    run,
    disabled,
    onStep,
}: Pick<Does, 'disabled' | 'onStep'> & { run: RunRow }) {
    const machine = run.machine?.name;
    const answer = (step: 'take_out' | 'still_in', text: string) => (
        <Button
            variant="secondary"
            disabled={disabled}
            onClick={() => onStep({ step, run: runOf(run) })}
        >
            {text}
        </Button>
    );

    return (
        <div
            role="group"
            aria-label={`Taken out of ${machine}, or still in it?`}
            className="flex flex-wrap gap-2"
        >
            {answer('take_out', 'Taken out')}
            {answer('still_in', 'Still in it')}
        </div>
    );
}

function whereabouts(load: Load): string {
    const { inside, waiting } = currentRun(load);

    if (inside) {
        return runInMachine(inside);
    }

    if (waiting) {
        return 'Waiting';
    }

    const { wash, dry } = load;

    if (dry?.state === 'in') {
        return runInMachine(dry);
    }

    return [wash, dry].some((run) => run?.state === 'out')
        ? 'Done'
        : 'Not done';
}
