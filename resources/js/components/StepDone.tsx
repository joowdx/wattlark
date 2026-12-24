import FormError from '@/components/FormError';
import NotReached from '@/components/NotReached';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { useMarkStep } from '@/hooks/useMarkStep';
import type { MarkedStep } from '@/types';

/** What was just marked, and the way back from it. */
export default function StepDone({ step }: { step: MarkedStep }) {
    const { mark, errors, unreached, sending } = useMarkStep(step.order);
    const { undoes, released } = step;

    return (
        <div className="flex flex-col gap-3">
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
            <FormError errors={errors} />
            {unreached && <NotReached />}
        </div>
    );
}
