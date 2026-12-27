import { takenNow } from '@/lib/addOns';
import type { AddOnsOf, TakenAddOn } from '@/lib/addOns';
import { offersOf } from '@/lib/offers';
import type { Offers, OnSale } from '@/lib/offers';
import { isOut } from '@/lib/orderThings';
import { boughtTogether } from '@/lib/queue';
import type { Single } from '@/lib/queue';
import { shortSupplies, unitsLeft } from '@/lib/unitsLeft';
import type { ShortSupply } from '@/lib/unitsLeft';
import type { CounterItem, OrderRow } from '@/types';

// Add-ons that an order in the queue gets later (024 US8). The app does the same in `ExtraDraft`.

type BoughtThing = Pick<CounterItem, 'kind' | 'icon' | 'colour' | 'name'> & {
    item_id: string;
    singles: Single[];
};

/** Something bought with an order, and what each single one of it can get now. */
export type Extended = BoughtThing &
    Offers & {
        /** The places, from 0, of those that left the shop (028). */
        out: number[];
    };

/** How many new ones each single item gets, by its key. */
export type Picks = Partial<Record<string, AddOnsOf>>;

export type NewAddOns = { at: number; single: Single; taken: TakenAddOn[] };

/** What the single item with this key was bought as; for what is in a package, that is the package. */
export function extendedBy(
    order: OrderRow,
    key: string,
    onSale: OnSale,
): Extended | undefined {
    const things = boughtTogether(order.items).flatMap(
        ({ package: within, items }): BoughtThing[] =>
            within ? [{ ...within, kind: 'package' }] : items,
    );
    const thing = things.find(({ singles }) =>
        singles.some((single) => single.key === key),
    );

    return (
        thing && {
            ...thing,
            ...offersOf(thing.item_id, onSale),
            out: [...thing.singles.keys()].filter((at) =>
                isOut(order, thing.singles[at]),
            ),
        }
    );
}

export const hasAlready = (single: Single, { id }: CounterItem) =>
    single.add_ons.some(({ item_id }) => item_id === id);

/** The places, from 0, that can still get it: one that is One only is not taken twice (AS8-2). */
export const freeFor = ({ singles, out }: Extended, addOn: CounterItem) =>
    [...singles.keys()].filter(
        (at) =>
            !out.includes(at) &&
            !(addOn.one_only && hasAlready(singles[at], addOn)),
    );

/** What is new with each single item as things are now, without those that get nothing. */
export const newWith = (of: Extended, picks: Picks): NewAddOns[] =>
    of.singles.flatMap((single, at) => {
        const offered = of.offered.filter((addOn) =>
            freeFor(of, addOn).includes(at),
        );
        const taken = takenNow(picks[single.key] ?? {}, offered, single.piece);

        return taken.length > 0 ? [{ at, single, taken }] : [];
    });

/** How many new ones the single items at these places get. */
export const eachGets = (
    { singles }: Extended,
    places: number[],
    picks: Picks,
    { id, one_only }: CounterItem,
) =>
    places.map((at) => {
        const n = picks[singles[at].key]?.[id] ?? 0;

        return one_only ? Math.min(n, 1) : n;
    });

/** `picks` with so many new ones of an add-on at these places. */
export const giveEach = (
    { singles }: Extended,
    places: number[],
    picks: Picks,
    { id }: CounterItem,
    gets: number[],
): Picks => ({
    ...picks,
    ...Object.fromEntries(
        places.map((at, i) => {
            const { key } = singles[at];

            return [key, { ...picks[key], [id]: gets[i] }];
        }),
    ),
});

/** What the new ones use too much of; what the order had before is off the stock already (027 AS2-7). */
export function shortFor(added: NewAddOns[], { rows }: OnSale): ShortSupply[] {
    const lines = added.flatMap(({ taken }) =>
        taken.map(({ item, quantity }) => ({ item_id: item.id, quantity })),
    );

    return shortSupplies(rows, unitsLeft(rows, lines), lines);
}
