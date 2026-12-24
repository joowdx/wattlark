import ReasonForm from '@/components/ReasonForm';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { soldText, unmarkedRuns } from '@/lib/queue';
import type { OrderRow as Order, StepSent } from '@/types';

/** Says what of an order is not done, and releases it for a reason (014 AS3-3). */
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
    const open = unmarkedRuns(order);

    return (
        <SheetView
            title={
                open.length > 0
                    ? `Not done yet: ${soldText(open)}.`
                    : 'Not packed yet.'
            }
        >
            <ReasonForm
                label="Why is it released now?"
                save="Release anyway"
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
