import { valueNames } from '@/lib/families';
import type { Family } from '@/lib/variants';
import type { CounterItem, CounterRow } from '@/types';

/** A product that is not sold is among the items only for what a sale uses of it (027). */
const isForSale = (item: CounterRow): item is CounterItem =>
    item.sold !== 'not_sold' && item.price !== null;

/** What the shop sells now, by its id. */
export type OnSale = {
    /** All that came, also what is only used. */
    rows: CounterRow[];
    items: Map<string, CounterItem>;
    families: Map<string, Family>;
};

/** An add-on that a variant cannot have, and the values that it is not for (024 AS2-18). */
export type RefusedAddOn = { item: CounterItem; values: string[] };

/** The add-ons that the shop sells now with an item, in the owner's order. */
export type Offers = { offered: CounterItem[]; refused: RefusedAddOn[] };

const byId = <Thing extends { id: string }>(things: Thing[]) =>
    new Map(things.map((thing) => [thing.id, thing]));

export const onSaleNow = (rows: CounterRow[], families: Family[]): OnSale => ({
    rows,
    items: byId(rows.filter(isForSale)),
    families: byId(families),
});

export function offersOf(itemId: string, { items, families }: OnSale): Offers {
    const item = items.get(itemId);
    const family = families.get(item?.family ?? '');
    const sold = (item?.add_ons ?? []).flatMap(({ id, not_for }) => {
        const addOn = items.get(id);

        return addOn ? [{ item: addOn, not_for }] : [];
    });

    return {
        offered: sold
            .filter(({ not_for }) => not_for.length === 0)
            .map(({ item }) => item),
        refused: sold
            .filter(({ not_for }) => not_for.length > 0)
            .map(({ item, not_for }) => ({
                item,
                values: valueNames(family, not_for),
            })),
    };
}

/** Whether an item has add-ons, also when this variant can have none of them. */
export const hasOffers = ({ offered, refused }: Offers) =>
    offered.length + refused.length > 0;
