import { amountText, packsText } from '@/lib/packs';
import { cn } from '@/lib/utils';
import type { Pack } from '@/types';

/** The units on hand in the list of products, and under them the packs they make (027 AS6-3). */
export default function StockUnits({
    units,
    unit,
    pack,
}: {
    units: number;
    unit: string | null;
    pack: Pack | null;
}) {
    const packs = packsText(units, unit, pack);

    return (
        <>
            <span
                className={cn(
                    'text-xl font-bold whitespace-nowrap',
                    units < 0 && 'text-destructive',
                )}
            >
                {amountText(units, null)}
            </span>
            {unit && (
                <span className="text-sm text-muted-foreground"> {unit}</span>
            )}
            {packs && (
                <span className="block text-sm text-muted-foreground">
                    {packs}
                </span>
            )}
        </>
    );
}
