import { useState } from 'react';
import FormError from '@/components/FormError';
import NotReached from '@/components/NotReached';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { useMarkStep } from '@/hooks/useMarkStep';
import type { MarkedStep } from '@/types';

const idOf = ({ undoes, text }: MarkedStep) => undoes ?? text;

/** What was just marked, and the way back from it, or why there is none. */
export default function StepDone({ step }: { step?: MarkedStep }) {
    const [last, setLast] = useState(step);

    if (step && (!last || idOf(step) !== idOf(last))) {
        setLast(step);
    }

    return last && <Marked key={idOf(last)} step={last} shown={!!step} />;
}

function Marked({
    step,
    shown,
}: {
    step: MarkedStep;
    /** The answer to a refused undo no longer has the step, only why. */
    shown: boolean;
}) {
    const { mark, errors, unreached, sending } = useMarkStep(step.order);
    const { undoes, released } = step;

    if (!shown && !unreached && Object.keys(errors).length === 0) {
        return null;
    }

    return (
        <div className="flex flex-col gap-3">
            {shown && (
                <Alert role="status" data-step-done>
                    <AlertDescription className="flex flex-wrap items-center justify-between gap-3 text-foreground">
                        <span className="font-semibold">{step.text}</span>
                        {undoes && (
                            <Button
                                size="sm"
                                variant="outline"
                                disabled={sending}
                                onClick={() =>
                                    mark(
                                        [
                                            {
                                                step: 'undo',
                                                undoes,
                                                reason: released
                                                    ? 'Tapped by mistake'
                                                    : undefined,
                                            },
                                        ],
                                        undoes,
                                    )
                                }
                            >
                                Undo
                            </Button>
                        )}
                    </AlertDescription>
                </Alert>
            )}
            <FormError errors={errors} />
            {unreached && <NotReached />}
        </div>
    );
}
