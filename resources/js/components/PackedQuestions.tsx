import { useState } from 'react';
import MachinePicker from '@/components/MachinePicker';
import ReasonForm from '@/components/ReasonForm';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { runName, runOf, unmarkedRuns } from '@/lib/queue';
import type { OrderRow as Order, QueueMachine, StepSent } from '@/types';

/**
 * Asks which machine each run nobody marked was in, or why it was not done, one after the other,
 * and then packs the order (014 Edge Cases). Nobody is asked for a time.
 */
export default function PackedQuestions({
    order,
    disabled,
    onAnswered,
    onBack,
    ...shown
}: {
    order: Order;
    orders: Order[];
    machines: QueueMachine[];
    now: number;
    tz: string;
    disabled: boolean;
    onAnswered: (steps: StepSent[]) => void;
    onBack: () => void;
}) {
    const [runs] = useState(() => unmarkedRuns(order));
    const [answers, setAnswers] = useState<StepSent[]>([]);
    const [undone, setUndone] = useState(false);
    // The last answer is sent; until then there is a run left to ask about.
    const run = runs[Math.min(answers.length, runs.length - 1)];
    const name = runName(run, order.runs);
    const washed = run.kind === 'washer' ? 'washed' : 'dried';
    const back = () => {
        if (undone) {
            setUndone(false);
        } else if (answers.length > 0) {
            setAnswers(answers.slice(0, -1));
        } else {
            onBack();
        }
    };
    const answer = (step: StepSent) => {
        const all = [...answers.slice(0, runs.length - 1), step];
        setUndone(false);

        if (all.length === runs.length) {
            onAnswered([...all, { step: 'packed' }]);
        } else {
            setAnswers(all);
        }
    };

    if (undone) {
        return (
            <SheetView title={`${name} was not ${washed}`}>
                <ReasonForm
                    save="Save"
                    disabled={disabled}
                    onSave={(reason) =>
                        answer({ step: 'not_done', run: runOf(run), reason })
                    }
                >
                    <Button
                        type="button"
                        variant="outline"
                        disabled={disabled}
                        onClick={back}
                    >
                        Back
                    </Button>
                </ReasonForm>
            </SheetView>
        );
    }

    return (
        <>
            <MachinePicker
                {...shown}
                key={`${run.kind}${run.no}`}
                title={`Which ${run.kind} was ${name} in?`}
                kind={run.kind}
                order={order}
                disabled={disabled}
                onPick={({ id }) =>
                    answer({
                        step: 'put_in',
                        run: runOf(run),
                        machine_id: id,
                        others: 'together',
                    })
                }
                onBack={back}
            />
            <Button
                variant="outline"
                disabled={disabled}
                onClick={() => setUndone(true)}
            >
                It was not {washed}
            </Button>
        </>
    );
}
