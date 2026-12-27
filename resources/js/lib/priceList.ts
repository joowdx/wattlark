import { rangeText, sellCards } from '@/lib/families';
import type { SellCard } from '@/lib/families';
import { counted } from '@/lib/labels';
import { amountText } from '@/lib/packs';
import { combinations } from '@/lib/variants';
import type { Family } from '@/lib/variants';
import type { CatalogueItem, QueueName } from '@/types';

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
    /** Null for a product that is not sold. */
    price: string | null;
    variants: VariantRow[];
    /** No sale has it, or any of its variants (030). */
    deletable: boolean;
};

/** What both shapes of the price list are given: a table when wide, rows when narrow. */
export type PriceListProps = {
    /** What the list is of, for who does not see it. */
    label: string;
    /** All sold, or none of them (027 AS3-5). */
    rows: PriceRow[];
    /** The whole price list. */
    items: CatalogueItem[];
    /** Those in use. */
    queues: QueueName[];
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
    onDelete: (row: PriceRow) => void;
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
                  price: priceOf(card.items),
                  variants: [],
                  deletable: card.items[0].never_sold === true,
              },
    );

/** `₱120.00 to ₱200.00`; null for a product that is not sold. */
function priceOf(items: CatalogueItem[]): string | null {
    const prices = items.flatMap(({ price }) => price ?? []);

    return prices.length > 0 ? rangeText(prices) : null;
}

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
            goes_from: all((item) => item.goes_from),
            used_by: items.flatMap(({ used_by = [] }) => used_by),
        },
        // What is off is not sold at its price.
        price: priceOf(on.length > 0 ? on : items),
        variants: variantRows(family, items),
        deletable: items.every(({ never_sold }) => never_sold),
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

/** `Queue: Shoes`, for a service that goes to one (028 AS2-3). */
export function queueText({ item }: PriceRow, queues: QueueName[]) {
    const queue = queues.find(({ id }) => id === item.queue_id);

    return queue ? `Queue: ${queue.name}` : null;
}

/** What stands for its uses: the item, or its variants that are on, all of them when none is. */
export function usingRows({ item, variants }: PriceRow) {
    if (variants.length === 0) {
        return [item];
    }

    const items = variants.flatMap(({ item: of, label }) =>
        of ? { ...of, name: label.split(', ').join(' ') } : [],
    );
    const on = items.filter(({ active }) => active);

    return on.length > 0 ? on : items;
}

/** What is on hand of a product, or of all its variants. */
export const unitsOf = ({ item, variants }: PriceRow): number =>
    (variants.length > 0 ? variants : [{ item }]).reduce(
        (sum, { item: of }) => sum + Math.max(of?.on_hand ?? 0, 0),
        0,
    );

/** `4 variants`, or the units of a product without variants. */
export const underName = ({ item, variants }: PriceRow): string | null =>
    variants.length > 0
        ? counted(variants.length, 'variant')
        : item.on_hand !== null
          ? `${amountText(item.on_hand, item.price ? null : item.unit)} on hand`
          : null;
