import ReasonForm from '@/components/ReasonForm';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { soldText, unmarkedRuns } from '@/lib/queue';
import type { OrderRow as Order, StepSent } from '@/types';

/** Says what of an order is not done or not paid, and releases it for a reason (014 AS3-3, AS8-6). */
export default function ReleaseForm({
    order,
    error,
    disabled,
    onStep,
    onBack,
}: {
    order: Order;
    error?: string;
    disabled: boolean;
    onStep: (step: StepSent) => void;
    onBack: () => void;
}) {
    return (
        <SheetView title={openText(order)}>
            <ReasonForm
                label="Why is it released now?"
                save={order.owed ? 'Release without payment' : 'Release anyway'}
                error={error}
                disabled={disabled}
                onSave={(reason) => onStep({ step: 'released', reason })}
            >
                <Button
                    type="button"
                    variant="outline"
                    disabled={disabled}
                    onClick={onBack}
                >
                    Back
                </Button>
            </ReasonForm>
        </SheetView>
    );
}

function openText(order: Order): string {
    const runs = unmarkedRuns(order);
    const work =
        runs.length > 0
            ? `Not done yet: ${soldText(runs)}.`
            : order.stage !== 'ready' && 'Not packed yet.';
    const money = order.owed && `Not paid ${order.owed.text}.`;

    return [work, money].filter(Boolean).join(' ');
}
