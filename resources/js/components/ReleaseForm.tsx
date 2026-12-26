import ReasonForm from '@/components/ReasonForm';
import SheetView from '@/components/SheetView';
import { Button } from '@/components/ui/button';
import { unfinishedText } from '@/lib/queue';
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
    const money = order.owed && `Not paid ${order.owed.text}.`;

    return [unfinishedText(order), money].filter(Boolean).join(' ');
}
