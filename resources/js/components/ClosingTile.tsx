import StatTile from '@/components/StatTile';
import { amountText, packsText } from '@/lib/packs';
import type { Pack } from '@/types';

/** The units at the end of the days, also in packs, and marked when below zero (027 AS2-8, AS6-3). */
export default function ClosingTile({
    units,
    unit,
    pack,
}: {
    units: number;
    unit: string | null;
    pack: Pack | null;
}) {
    const packs = packsText(units, unit, pack);

    if (units < 0) {
        return (
            <StatTile
                label="Closing"
                value={
                    <span className="text-destructive">
                        {amountText(units, null)}
                    </span>
                }
            >
                <dd className="mt-1 text-sm font-semibold text-destructive">
                    Below zero
                </dd>
            </StatTile>
        );
    }

    return (
        <StatTile label="Closing" value={amountText(units, null)}>
            {packs && (
                <dd className="mt-1 text-sm text-muted-foreground">{packs}</dd>
            )}
        </StatTile>
    );
}
