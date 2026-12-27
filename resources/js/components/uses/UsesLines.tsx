import type { CatalogueItem } from '@/types';
import { leftOutTexts, usesTexts } from '@/lib/usesText';
import type { UsingRow } from '@/lib/usesText';

/** On Prices, under the name of an item: what it uses (027 AS1-4) or leaves out (AS4-5). */
export default function UsesLines({
    rows,
    items,
}: {
    /** The item, or each of its variants by name. */
    rows: (UsingRow & Pick<CatalogueItem, 'left_out'>)[];
    /** The whole price list. */
    items: CatalogueItem[];
}) {
    const leftOut = rows.flatMap(({ left_out = [] }) => left_out);

    return (
        <>
            {usesTexts(rows).map((text) => (
                <Line key={text} says="Uses" text={text} />
            ))}
            {leftOutTexts(leftOut, items).map((text) => (
                <Line key={text} says="Leaves out" text={text} />
            ))}
        </>
    );
}

function Line({ says, text }: { says: string; text: string }) {
    return (
        <p className="text-sm wrap-anywhere">
            <span className="text-muted-foreground">{says} </span>
            {text}
        </p>
    );
}
