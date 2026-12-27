import { TriangleAlertIcon } from 'lucide-react';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { amountText } from '@/lib/packs';
import type { ShortSupply } from '@/lib/unitsLeft';
import { cn } from '@/lib/utils';

/** Too little of what the sale uses, once for each product: it only warns (027 AS2-7). */
export default function ShortSupplies({
    short,
    className,
}: {
    short: ShortSupply[];
    className?: string;
}) {
    return (
        <div
            aria-live="polite"
            className={cn('w-full empty:sr-only', className)}
        >
            {short.length > 0 && (
                // The words are read out by what is around them, and not a second time as an alert.
                <Alert
                    role={undefined}
                    className="border border-warning/50 bg-warning/10 px-3 py-2.5 text-warning"
                >
                    <TriangleAlertIcon aria-hidden="true" />
                    <AlertDescription className="gap-1 font-semibold text-warning">
                        {short.map((supply) => (
                            <p key={supply.id} className="wrap-anywhere">
                                {shortText(supply)}
                            </p>
                        ))}
                    </AlertDescription>
                </Alert>
            )}
        </div>
    );
}

/** What is measured and not counted by the piece needs its unit to be understood. */
const MEASURES = ['ml', 'l', 'g', 'kg'];

function shortText({ name, unit, left }: ShortSupply): string {
    if (left === 0) {
        return `${name}: none left in stock`;
    }

    const measure = unit && MEASURES.includes(unit.toLowerCase()) ? unit : null;

    return `${name}: only ${amountText(left, measure)} left in stock`;
}
