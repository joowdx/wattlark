import { Link, usePage } from '@inertiajs/react';
import { paymentsTaken, withFilters } from '@/lib/routes';
import type { MethodTotal, Money, PaymentFilters, SharedProps } from '@/types';

/** What cash or one method took, opening the payments it adds up (026 AS1-6). */
export function TakenFigure({
    method,
    total,
    within,
}: {
    /** `cash`, or the id of a method. */
    method: string;
    total: Money;
    within: Partial<PaymentFilters>;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;

    return (
        <Link
            href={withFilters(paymentsTaken.index.url(shop.id), {
                method,
                ...within,
            })}
            className="inline-flex min-h-11 items-center underline underline-offset-4"
        >
            {total.text}
        </Link>
    );
}

/** What one method took, or a dash where it took nothing. */
export function MethodFigure({
    total,
    within,
}: {
    total: MethodTotal | undefined;
    within: Partial<PaymentFilters>;
}) {
    return total ? (
        <TakenFigure method={total.id} total={total.total} within={within} />
    ) : (
        <span className="text-muted-foreground">—</span>
    );
}

export const ofMethod = (totals: MethodTotal[], id: string) =>
    totals.find((t) => t.id === id);

/** Every method in either list once, in the order of the first, then of the second. */
export function eitherMethod(a: MethodTotal[], b: MethodTotal[]) {
    return [...a, ...b.filter((t) => !ofMethod(a, t.id))];
}

/** What cash and each method took, for a sentence: `₱20.00 cash, ₱15.00 Maya`. */
export function tookText(cash: Money, methods: MethodTotal[]): string {
    return [
        `${cash.text} cash`,
        ...methods.map((m) => `${m.total.text} ${m.name}`),
    ].join(', ');
}
