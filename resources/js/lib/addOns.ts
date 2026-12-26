import type { CounterItem } from '@/types';

// What a tap on an add-on does (024 research R14). The app does the same, and the server checks it
// again; the examples for all three are in `tests/fixtures/add_ons.json`.

const MOST_OF_ONE = 99;
/** The most rows of add-ons in one sale. */
export const MOST_ROWS = 200;

/** How many a single item has of each add-on, by its id. */
export type AddOnsOf = Partial<Record<string, number>>;

/** One single item, by its place from 0, or all of the line. */
export type At = number | 'all';

/** What counts for one add-on besides how many the single items of the line have. */
export type Limits = {
    oneOnly: boolean;
    /** Null for a service. */
    onHand: number | null;
    /** Its units in the rest of the sale. */
    elsewhere: number;
    /** The rows of add-ons in the sale besides those of it in this line. */
    rowsElsewhere: number;
};

/** Why nothing changed. */
export type Refusal = 'on_hand' | 'limit';
export type Change = { has: number[]; says: Refusal | null };

const sum = (numbers: number[]) => numbers.reduce((a, b) => a + b, 0);
const rows = (has: number[]) => has.filter((n) => n > 0).length;
const isAt = (at: At, i: number) => at === 'all' || at === i;

/** `next` in place of `has`, unless there is too little of it or it would be too many rows. */
function changed(has: number[], next: number[], limits: Limits): Change {
    const { onHand, elsewhere, rowsElsewhere } = limits;

    if (
        onHand !== null &&
        sum(next) > sum(has) &&
        sum(next) + elsewhere > onHand
    ) {
        return { has, says: 'on_hand' };
    }

    if (rows(next) > rows(has) && rows(next) + rowsElsewhere > MOST_ROWS) {
        return { has, says: 'limit' };
    }

    return { has: next, says: null };
}

/**
 * Gives one to each that has none; when all have it, All and One only take it off. How many the others
 * have does not change.
 */
export function tap(has: number[], at: At, limits: Limits): Change {
    const all = has.every((n, i) => n > 0 || !isAt(at, i));
    const off = all && (at === 'all' || limits.oneOnly);
    const next = has.map((n, i) =>
        isAt(at, i) ? (off ? 0 : Math.max(n, 1)) : n,
    );

    return changed(has, next, limits);
}

export const more = (has: number[], at: number, limits: Limits): Change =>
    changed(
        has,
        has.with(at, Math.min(has[at] + 1, limits.oneOnly ? 1 : MOST_OF_ONE)),
        limits,
    );

export const less = (has: number[], at: number): number[] =>
    has.with(at, Math.max(has[at] - 1, 0));

/** Whether a tile is picked, and how many have it: of all the single items, or of this one. */
export function tileOf(has: number[], at: At): { on: boolean; have: number } {
    const have = at === 'all' ? rows(has) : has[at];

    return { on: at === 'all' ? have === has.length : have > 0, have };
}

/** What the taken ones cost together. */
export const costMinor = (
    taken: { quantity: number; price_minor: number }[],
): number => sum(taken.map((t) => t.quantity * t.price_minor));

/** An add-on taken with one single item, counted from 1. */
export type TakenAddOn = {
    piece: number;
    item: CounterItem;
    quantity: number;
};

/**
 * What a single item has as things are now, in the owner's order: nothing that is not offered any
 * more, and one of what became One only.
 */
export const takenNow = (
    has: AddOnsOf,
    offered: CounterItem[],
    piece: number,
): TakenAddOn[] =>
    offered.flatMap((item) => {
        const n = has[item.id] ?? 0;

        return n > 0 ? [{ piece, item, quantity: item.one_only ? 1 : n }] : [];
    });
