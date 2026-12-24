import type { MethodTotal, Money } from '@/types';

/** What one method took, or a dash where it took nothing. */
export function MethodFigure({ total }: { total: MethodTotal | undefined }) {
    return total ? (
        total.total.text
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
