import type { Asked, Asks, ItemKind } from '@/types';

// What an item asks for when it is sold, and whether the queue follows it (021 US1).

export const ASKS: { value: Asks; label: string }[] = [
    { value: 'no', label: "Don't ask" },
    { value: 'optional', label: 'Optional' },
    { value: 'required', label: 'Required' },
];

const STRICTNESS: Asks[] = ['no', 'optional', 'required'];

/** What a whole sale asks for, from what each of its items does. */
export const strictest = (asks: Asks[]): Asks =>
    STRICTNESS.findLast((a) => asks.includes(a)) ?? 'no';

/** The kinds the owner sets this for; a product asks nothing and a package asks for its parts. */
export type AskingKind = 'washer' | 'dryer' | 'service';

export const canAsk = (kind: ItemKind): kind is AskingKind =>
    kind !== 'product' && kind !== 'package';

/** What a new item of `kind` starts with, as the server's `AskedFor::start`. */
export const startingAsks = (kind: ItemKind): Asked => ({
    asks_photo: 'no',
    asks_name: kind === 'washer' || kind === 'dryer' ? 'optional' : 'no',
    tracked: false,
});

/** The signs of an item in the price list: nothing for what it does not ask for. */
export const asksSigns = (item: Asked): string[] => [
    ...sign('Photo', item.asks_photo),
    ...sign('Name', item.asks_name),
    ...(item.tracked ? ['Tracked'] : []),
];

const sign = (what: string, asks: Asks): string[] =>
    ({ no: [], optional: [`${what} (optional)`], required: [what] })[asks];
