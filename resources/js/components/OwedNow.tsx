import { Button } from '@/components/ui/button';
import type { Money } from '@/types';

/** All that is owed for an order, whichever of its sales it is for (024 AS8-6). */
export default function OwedNow({
    owed,
    disabled,
    onPay,
}: {
    owed: Money;
    disabled: boolean;
    /** Missing where taking the payment is the main button. */
    onPay?: () => void;
}) {
    return (
        <div className="flex flex-wrap items-center justify-between gap-3">
            <p>
                <span className="block text-sm text-muted-foreground">
                    Owed
                </span>
                <strong className="text-xl font-bold text-warning tabular-nums">
                    {owed.text}
                </strong>
            </p>
            {onPay && (
                <Button variant="outline" disabled={disabled} onClick={onPay}>
                    Take payment
                </Button>
            )}
        </div>
    );
}
