import { pickedVariant } from '@/lib/variants';
import type { Family, Picked, Variant } from '@/lib/variants';
import type { CounterItem, Money } from '@/types';

// An item with variants is one card to tap at the Counter (025 AS2-1).

/** What one card is for: an item, or all the variants of one, which share its picture. */
export type SellCard<Item = CounterItem> = {
    id: string;
    name: string;
    items: Item[];
    family?: Family;
};

/** Each family once, at the place of its first variant. */
export function sellCards<
    Item extends { id: string; name: string; family?: string },
>(items: Item[], families: Family[]): SellCard<Item>[] {
    const cards = new Map<string, SellCard<Item>>();

    for (const item of items) {
        const family = families.find(({ id }) => id === item.family);
        const id = family?.id ?? item.id;
        const card = cards.get(id);

        if (card) {
            card.items.push(item);
        } else {
            const { name } = family ?? item;
            cards.set(id, { id, name, items: [item], family });
        }
    }

    return [...cards.values()];
}

/** `₱120.00 to ₱200.00`, or the one price when all are the same. */
export const priceRange = (items: { price: Money }[]) =>
    rangeText(items.map(({ price }) => price));

export function rangeText(of: Money[]): string {
    const prices = of.toSorted((a, b) => a.minor - b.minor);
    const [low, high] = [prices[0], prices[prices.length - 1]];

    return low.minor === high.minor ? low.text : `${low.text} to ${high.text}`;
}

/** As the rules for what can be picked need it. */
export const asVariant = (item: CounterItem): Variant => ({
    id: item.id,
    values: item.values ?? [],
    price_minor: item.price.minor,
    on_hand: item.on_hand,
});

/** The variant with all the picked values; none while one is missing. */
export const pickedItem = (
    variants: CounterItem[],
    picked: Picked,
): CounterItem | undefined => {
    const id = pickedVariant(variants.map(asVariant), picked)?.id;

    return variants.find((variant) => variant.id === id);
};

/** The names of the values with these ids, in the order of the options. */
export const valueNames = (
    family: Family | undefined,
    ids: string[] = [],
): string[] =>
    (family?.options ?? [])
        .flatMap(({ values }) => values)
        .filter(({ id }) => ids.includes(id))
        .map(({ name }) => name);

/** What a choice offers; variants of one item are told apart by their values alone (025 AS5-2). */
export function namedAsPicks(
    items: CounterItem[],
    families: Family[],
): CounterItem[] {
    const family = families.find(({ id }) => id === items[0]?.family);

    return family && items.every((item) => item.family === family.id)
        ? items.map((item) => ({
              ...item,
              name: valueNames(family, item.values).join(', '),
          }))
        : items;
}
