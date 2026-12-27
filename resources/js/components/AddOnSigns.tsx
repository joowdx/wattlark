import { Badge } from '@/components/ui/badge';
import { cannotBeSold, soldAs } from '@/lib/soldAs';
import type { CatalogueItem } from '@/types';

/** That an item is not sold on its own, after its name on Prices (024 AS3-6). */
export function SoldSigns({ item }: { item: CatalogueItem }) {
    const { sold = 'alone' } = item;

    return (
        sold !== 'alone' && (
            <>
                <Badge variant="outline">{soldAs(sold).label}</Badge>
                {cannotBeSold(item) && (
                    <Badge variant="outline" className="text-warning">
                        Cannot be sold yet
                    </Badge>
                )}
            </>
        )
    );
}

/** The add-ons of an item, under it on Prices (024 AS1-4). */
export function OfferedAddOns({
    of,
    items,
}: {
    of: CatalogueItem;
    /** The whole price list. */
    items: CatalogueItem[];
}) {
    const offered = (of.add_ons ?? []).flatMap(
        (id) => items.find((i) => i.id === id) ?? [],
    );

    return (
        offered.length > 0 && (
            <ul
                aria-label={`Add-ons of ${of.name}`}
                className="mt-1 flex flex-wrap gap-1.5"
            >
                {offered.map(({ id, name }) => (
                    <li key={id}>
                        <Badge
                            variant="secondary"
                            className="text-sm font-normal whitespace-normal"
                        >
                            {name}
                        </Badge>
                    </li>
                ))}
            </ul>
        )
    );
}
