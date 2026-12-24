import Field from '@/components/Field';
import PaymentCard from '@/components/PaymentCard';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { paidBy } from '@/lib/labels';
import type { CounterMethod } from '@/types';

export const CASH = 'cash';
export const LATER = 'later';

/**
 * How a sale is paid (015 AS2-9): cash or one of the shop's methods, with what the customer needs
 * to pay by it and the reference number of the payment.
 */
export default function PaymentChoice({
    methods,
    later = false,
    payBy,
    onPayBy,
    reference,
    onReference,
    totalMinor,
    errors,
}: {
    methods: CounterMethod[];
    /** Whether it may be left for later (014 US8). */
    later?: boolean;
    /** `cash`, `later` or the id of a method. */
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
            {(methods.length > 0 || later || payBy !== CASH) && (
                <ToggleGroup
                    type="single"
                    aria-label="Payment"
                    spacing={2}
                    value={payBy}
                    onValueChange={(v) => v && onPayBy(v)}
                    className="mt-1 grid w-full grid-cols-2 gap-2"
                >
                    {[
                        { id: CASH, name: paidBy(null) },
                        ...methods,
                        ...(later ? [{ id: LATER, name: 'Pay later' }] : []),
                    ].map((p) => (
                        <ToggleGroupItem
                            key={p.id}
                            value={p.id}
                            className="h-auto min-h-11.5 rounded-lg bg-[#2e2e2e] text-base font-bold wrap-anywhere whitespace-normal hover:bg-[#383838] hover:text-foreground data-[state=on]:bg-[#2e2e2e] data-[state=on]:text-primary data-[state=on]:inset-ring-2 data-[state=on]:inset-ring-primary"
                        >
                            {p.name}
                        </ToggleGroupItem>
                    ))}
                </ToggleGroup>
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
                    name="reference"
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
