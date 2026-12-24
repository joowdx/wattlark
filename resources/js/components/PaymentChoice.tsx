import Field from '@/components/Field';
import PaymentCard from '@/components/PaymentCard';
import { Label } from '@/components/ui/label';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { paidBy } from '@/lib/labels';
import type { CounterMethod } from '@/types';

export const CASH = 'cash';

/**
 * How a sale is paid (015 AS2-9): cash or one of the shop's methods, with what the customer needs
 * to pay by it and the reference number of the payment.
 */
export default function PaymentChoice({
    methods,
    payBy,
    onPayBy,
    reference,
    onReference,
    totalMinor,
    errors,
}: {
    methods: CounterMethod[];
    /** `cash` or the id of a method. */
    payBy: string;
    onPayBy: (payBy: string) => void;
    reference: string;
    onReference: (reference: string) => void;
    totalMinor: number;
    errors: Partial<Record<string, string>>;
}) {
    const method = methods.find((m) => m.id === payBy);

    return (
        <>
            {(methods.length > 0 || payBy !== CASH) && (
                <div className="grid gap-1.5">
                    <Label id="payment-label">Payment</Label>
                    <ToggleGroup
                        type="single"
                        variant="outline"
                        aria-labelledby="payment-label"
                        value={payBy}
                        onValueChange={(v) => v && onPayBy(v)}
                        className="flex-wrap self-start"
                    >
                        {[{ id: CASH, name: paidBy(null) }, ...methods].map(
                            (p) => (
                                <ToggleGroupItem
                                    key={p.id}
                                    value={p.id}
                                    className="min-h-11 px-5"
                                >
                                    {p.name}
                                </ToggleGroupItem>
                            ),
                        )}
                    </ToggleGroup>
                </div>
            )}
            {errors.version_id && (
                <p className="text-sm text-destructive" role="alert">
                    {errors.version_id}
                </p>
            )}
            {method && totalMinor > 0 && (
                <PaymentCard
                    key={method.version_id}
                    method={method}
                    totalMinor={totalMinor}
                />
            )}
            {method?.asks_reference && (
                <Field
                    id="payment-reference"
                    label={`${method.name} reference number`}
                    hint="From the customer's receipt."
                    autoComplete="off"
                    value={reference}
                    onChange={(e) => onReference(e.target.value)}
                    error={errors.reference}
                />
            )}
        </>
    );
}
