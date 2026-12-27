import { isChoice, partsSold } from '@/lib/packages';
import type { PartSold } from '@/lib/packages';
import { leftAfterUses, shortOf, usedBy } from '@/lib/uses';
import type { UsingLine } from '@/lib/uses';
import type { CounterItem, CounterRow } from '@/types';

// Nothing is sold that is not on hand (010 FR-006). What a sale uses is only shown, and warns when
// there is too little of it (027 research R6).

/**
 * The units of each product that a sale leaves, below zero when it takes too many. What is not in
 * it has no units to count.
 */
export type UnitsLeft = Map<string, number>;

export const unitsLeft = (items: CounterRow[], taken: PartSold[]) =>
    without(
        new Map(
            items.flatMap(({ id, on_hand }) =>
                on_hand === null ? [] : [[id, on_hand]],
            ),
        ),
        taken,
    );

function without(left: UnitsLeft, taken: PartSold[]): UnitsLeft {
    const after = new Map(left);

    for (const { item_id, quantity } of taken) {
        const units = after.get(item_id);

        if (units !== undefined) {
            after.set(item_id, units - quantity);
        }
    }

    return after;
}

/** What the cards show: `left` less what the lines use. */
export const unitsAfterUses = (
    items: CounterRow[],
    left: UnitsLeft,
    lines: UsingLine[],
): UnitsLeft => leftAfterUses(left, usedBy(items, lines));

/** A product that a sale uses more of than is left. */
export type ShortSupply = {
    id: string;
    name: string;
    unit: string | null;
    left: number;
};

export const shortSupplies = (
    items: CounterRow[],
    left: UnitsLeft,
    lines: UsingLine[],
): ShortSupply[] =>
    shortOf(left, usedBy(items, lines)).flatMap(({ product_id, left }) =>
        items
            .filter(({ id }) => id === product_id)
            .map(({ id, name, unit }) => ({ id, name, unit, left })),
    );

export const has = (left: UnitsLeft, { item_id, quantity }: PartSold) =>
    quantity <= (left.get(item_id) ?? Infinity);

/** Whether there is enough for all of `parts` together. */
export function hasAll(left: UnitsLeft, parts: PartSold[]): boolean {
    const after = without(left, parts);

    return parts.every((part) => has(after, { ...part, quantity: 0 }));
}

/**
 * The picks for one of `item` from what is left: the usual products, and none in a choice whose
 * usual one ran out. Null when there is not enough for it.
 */
export function picksFrom(left: UnitsLeft, item: CounterItem): string[] | null {
    const parts = item.parts ?? [];

    if (parts.length === 0) {
        return hasAll(left, [{ item_id: item.id, quantity: 1 }]) ? [] : null;
    }

    const fixed = partsSold(
        parts.filter((part) => !isChoice(part)),
        [],
    );

    if (!hasAll(left, fixed)) {
        return null;
    }

    let rest = without(left, fixed);
    const picks: string[] = [];

    for (const { items, usual, quantity } of parts.filter(isChoice)) {
        const enough = (item_id: string) => has(rest, { item_id, quantity });

        if (!items.some(enough)) {
            return null;
        }

        const pick = usual && enough(usual) ? usual : '';
        picks.push(pick);
        rest = without(rest, [{ item_id: pick, quantity }]);
    }

    return picks;
}

/** "Only 2 Ariel left", for the first product of `taken` that there is not enough of; null for none. */
export function shortage(
    items: CounterRow[],
    taken: PartSold[],
): string | null {
    const left = unitsLeft(items, taken);
    const short = taken.find(
        ({ item_id }) => !has(left, { item_id, quantity: 0 }),
    );
    const item = items.find(({ id }) => id === short?.item_id);

    if (!item) {
        return null;
    }

    return (item.on_hand ?? 0) > 0
        ? `Only ${item.on_hand} ${item.name} left`
        : `No ${item.name} left`;
}

type Counted = Pick<CounterItem, 'on_hand'>;

/** "34 on hand" of what has units to count; nothing of anything else. */
export const onHand = ({ on_hand }: Counted): string[] =>
    on_hand === null ? [] : [`${Math.max(on_hand, 0)} on hand`];

/** Why something cannot be taken that has too few units. */
export const tooFew = ({ on_hand }: Counted): string =>
    (on_hand ?? 0) > 0 ? `Only ${on_hand} on hand` : 'None on hand';
