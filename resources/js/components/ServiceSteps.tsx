import { Button } from '@/components/ui/button';
import { useLabels } from '@/lib/labels';
import { partsOf, servicesText, stageText, statusLines } from '@/lib/queue';
import { cn } from '@/lib/utils';
import type { OrderRow as Order, Stage, StepSent } from '@/types';

const TRACK: Stage[] = ['to_do', 'in_progress', 'ready', 'released'];

/** How far the services of an order are, and their next step (021 AS4-2). */
export default function ServiceSteps({
    order,
    now,
    tz,
    disabled,
    onStep,
}: {
    order: Order;
    now: number;
    tz: string;
    disabled: boolean;
    onStep: (step: StepSent) => void;
}) {
    const stage = order.services?.stage;
    const lines = statusLines(order, 'services', [], useLabels(), now, tz);

    return (
        <>
            {partsOf(order).length > 1 && (
                <h3 className="font-bold">{servicesText(order)}</h3>
            )}
            <ol
                aria-label="Services"
                className="grid grid-cols-4 gap-1.5 text-sm"
            >
                {TRACK.map((at) => (
                    <li
                        key={at}
                        aria-current={at === stage ? 'step' : undefined}
                        className={cn(
                            'border-t-4 pt-1.5',
                            at === stage
                                ? 'border-primary font-bold'
                                : 'text-muted-foreground',
                        )}
                    >
                        {stageText(at)}
                    </li>
                ))}
            </ol>
            {lines.map(({ shown }) => (
                <p key={shown}>{shown}</p>
            ))}
            {stage === 'to_do' && (
                <Button
                    disabled={disabled}
                    onClick={() => onStep({ step: 'started' })}
                >
                    Start
                </Button>
            )}
            {stage === 'in_progress' && (
                <Button
                    disabled={disabled}
                    onClick={() => onStep({ step: 'finished' })}
                >
                    Done
                </Button>
            )}
        </>
    );
}
