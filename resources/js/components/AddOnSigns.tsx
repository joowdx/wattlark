import { Badge } from '@/components/ui/badge';
import { valueNames } from '@/lib/families';
import { cannotBeSold, soldAs } from '@/lib/soldAs';
import type { Family } from '@/lib/variants';
import type { CatalogueItem } from '@/types';

/** That an item is not sold on its own, after its name on Prices (024 AS3-6). */
export function SoldSigns({ item }: { item: CatalogueItem }) {
    const { sold = 'alone' } = item;

    return (
        sold !== 'alone' &&
        // On Prices these are together, under that name.
        sold !== 'not_sold' && (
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
    family,
}: {
    of: CatalogueItem;
    /** The whole price list. */
    items: CatalogueItem[];
    /** Of an item with variants: some add-ons are not for all of them. */
    family?: Family;
}) {
    const notFor = (addOn: string) =>
        valueNames(family, of.not_for?.[addOn]).join(', ');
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
                            className="gap-1.5 text-sm font-normal whitespace-normal"
                        >
                            {name}
                            {notFor(id) && (
                                <strong className="font-semibold text-warning">
                                    Not for {notFor(id)}
                                </strong>
                            )}
                        </Badge>
                    </li>
                ))}
            </ul>
        )
    );
}
