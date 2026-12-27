import { priceRange, sellCards } from '@/lib/families';
import type { SellCard } from '@/lib/families';
import { counted } from '@/lib/labels';
import { combinations } from '@/lib/variants';
import type { Family } from '@/lib/variants';
import type { CatalogueItem } from '@/types';

/** What a button of the list is for: an item as a whole, or one of its variants. */
export type Priced = {
    /** Its row is `item-…` with this. */
    id: string;
    name: string;
    /** What it is saved by; a variant that was never on has none. */
    item?: CatalogueItem;
    /** Of an item with variants, as a whole. */
    family?: Family;
};

export type VariantRow = Priced & {
    /** The names of its values. */
    label: string;
};

/** A row of the price list. An item with variants is one, which opens to them (025 AS1-8). */
export type PriceRow = Priced & {
    /** What all its variants have alike, and on sale when one of them is. */
    item: CatalogueItem;
    price: string;
    variants: VariantRow[];
};

/** What both shapes of the price list are given: a table when wide, rows when narrow. */
export type PriceListProps = {
    rows: PriceRow[];
    /** The whole price list. */
    items: CatalogueItem[];
    currency: string;
    /** The shop's time zone. */
    tz: string;
    /** The id of what is now being put back. */
    busy: string | null;
    /** The ids of the rows that are open. */
    open: string[];
    onOpen: (id: string) => void;
    onEdit: (item: CatalogueItem) => void;
    onRetire: (which: Priced) => void;
    onPutBack: (which: Priced) => void;
};

export const priceRows = (
    items: CatalogueItem[],
    families: Family[],
): PriceRow[] =>
    sellCards(items, families).map((card) =>
        card.family
            ? familyRow(card, card.family)
            : {
                  id: card.id,
                  name: card.name,
                  item: card.items[0],
                  price: card.items[0].price.text,
                  variants: [],
              },
    );

function familyRow(
    { id, name, items }: SellCard<CatalogueItem>,
    family: Family,
): PriceRow {
    const on = items.filter(({ active }) => active);
    const all = (names: (item: CatalogueItem) => string[] | undefined) => [
        ...new Set(items.flatMap((item) => names(item) ?? [])),
    ];

    return {
        id,
        name,
        family,
        item: {
            ...items[0],
            name,
            active: on.length > 0,
            low: on.some(({ low }) => low),
            offered_by: all((item) => item.offered_by),
            picked_in: all((item) => item.picked_in),
        },
        // What is off is not sold at its price.
        price: priceRange(on.length > 0 ? on : items),
        variants: variantRows(family, items),
    };
}

/** Also the combinations that were never on, which have no item. */
const variantRows = (family: Family, items: CatalogueItem[]): VariantRow[] =>
    combinations(family.options.map(({ values }) => values)).map((values) => {
        const ids = values.map(({ id }) => id);
        const label = values.map(({ name }) => name).join(', ');
        const item = items.find((i) =>
            ids.every((id) => i.values?.includes(id)),
        );

        return {
            id: item?.id ?? [family.id, ...ids].join('-'),
            name: `${family.name}, ${label}`,
            label,
            item,
        };
    });

/** `4 variants`, or the units of a product without variants. */
export const underName = ({ item, variants }: PriceRow): string | null =>
    variants.length > 0
        ? counted(variants.length, 'variant')
        : item.on_hand !== null
          ? `${item.on_hand} on hand`
          : null;
