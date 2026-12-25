import { Button } from '@/components/ui/button';
import { useLabels } from '@/lib/labels';
import {
    currentRun,
    loadsOf,
    loadText,
    runInMachine,
    runOf,
    statusLines,
} from '@/lib/queue';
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
 * What an order's bags can do next: one main button, or a line with its own button for each when
 * there are several (014 AS2-10).
 */
export default function LoadSteps({
    order,
    machines,
    now,
    tz,
    onPacked,
    onRelease,
    onPay,
    ...does
}: Does & {
    order: Order;
    machines: QueueMachine[];
    now: number;
    tz: string;
    onPacked: () => void;
    /** Asks why, for an order that is not ready or not paid. */
    onRelease: () => void;
    /** Takes what is owed, and releases it in one go. */
    onPay: (release: boolean) => void;
}) {
    const { disabled, onStep } = does;
    const lines = statusLines(order, machines, useLabels(), now, tz);
    const loads = loadsOf(order);
    const done = order.stage === 'drying' || order.stage === 'to_fold';
    const packed = order.stage !== 'ready' && (
        <Button
            variant={done ? 'default' : 'outline'}
            disabled={disabled}
            onClick={onPacked}
        >
            Packed
        </Button>
    );
    const main = done || order.stage === 'ready';

    return (
        <>
            <ul>
                {lines.map(({ shown }, i) => (
                    // Two washes in one machine read the same.
                    <li key={i}>{shown}</li>
                ))}
            </ul>
            {order.runs
                .filter((run) => run.again)
                .map((run) => (
                    <StartedAgain
                        key={`${run.kind}${run.no}`}
                        run={run}
                        {...does}
                    />
                ))}
            {done && packed}
            {order.stage === 'ready' && order.owed && (
                <Button disabled={disabled} onClick={() => onPay(true)}>
                    Take payment
                </Button>
            )}
            {order.stage === 'ready' && !order.owed && (
                <Button
                    disabled={disabled}
                    onClick={() => onStep({ step: 'released' })}
                >
                    Released
                </Button>
            )}
            {order.stage !== 'ready' &&
                (loads.length === 1 ? (
                    <LoadButtons load={loads[0]} main={!main} {...does} />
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
                                    {whereabouts(load)}
                                </span>
                                <LoadButtons load={load} several {...does} />
                            </li>
                        ))}
                    </ul>
                ))}
            <div className="flex flex-wrap gap-2">
                {!done && packed}
                {order.stage !== 'ready' && order.owed && (
                    <Button
                        variant="outline"
                        disabled={disabled}
                        onClick={() => onPay(false)}
                    >
                        Take payment
                    </Button>
                )}
                {order.undoes_next && (
                    <Button
                        variant="outline"
                        disabled={disabled}
                        onClick={() =>
                            onStep({
                                step: 'undo',
                                undoes: order.undoes_next!,
                            })
                        }
                    >
                        Undo last step
                    </Button>
                )}
                {(order.stage !== 'ready' || order.owed) && (
                    <Button
                        variant="outline"
                        disabled={disabled}
                        onClick={onRelease}
                    >
                        {order.stage === 'ready'
                            ? 'Release without payment'
                            : 'Release now'}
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
