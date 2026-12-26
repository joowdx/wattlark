import { useState } from 'react';
import { useAddOns } from '@/hooks/useAddOns';
import { usePieces } from '@/hooks/usePieces';
import type { Limits } from '@/lib/addOns';
import { strictest } from '@/lib/asks';
import { NOTHING } from '@/lib/linePhotos';
import { choiceNames, isChoice, lineLike } from '@/lib/packages';
import {
    eachHas,
    goneName,
    isForSale,
    isWaiting,
    itemsIn,
    lineNow,
    namedPieces,
    sentLine,
    takenIn,
    usingLine,
} from '@/lib/saleLines';
import type { CounterLine, Draft } from '@/lib/saleLines';
import {
    has,
    hasAll,
    picksFrom,
    shortage,
    shortSupplies,
    unitsAfterUses,
    unitsLeft,
} from '@/lib/unitsLeft';
import { comingOff } from '@/lib/erasing';
import type { Family } from '@/lib/variants';
import type { CounterItem, CounterRow } from '@/types';

/** The most that the server takes in one line. */
const MOST_UNITS = 999;

/** What was last taken off a line, to bring it back. */
type Removed = {
    line: number;
    at: number;
    units: number[];
    text: string;
    /** The line itself when all of it went, and its place. */
    whole?: { draft: Draft; place: number };
};

/** The lines of a sale being rung up from `items` (011 AS4-1, 018 US2). */
export function useSaleLines(items: CounterRow[], families: Family[] = []) {
    const [drafts, setDrafts] = useState<Draft[]>([]);
    const [next, setNext] = useState(0);
    const [removed, setRemoved] = useState<Removed>();
    const { piecesOf, change: take, refuse } = usePieces();
    const forSale = items.filter(isForSale);
    const byId = new Map(forSale.map((item) => [item.id, item]));
    const onSale = {
        items: byId,
        families: new Map(families.map((family) => [family.id, family])),
    };
    const addOns = useAddOns();
    const lines = drafts.map((d) => lineNow(d, onSale, piecesOf, addOns.of));
    /** All that is in the sale: items, what is in the packages, and add-ons. */
    const taken = lines.flatMap(takenIn);
    const sold = taken.flatMap(({ item_id }) => byId.get(item_id) ?? []);
    const left = unitsLeft(items, taken);
    const using = lines.map(usingLine);
    const afterUses = unitsAfterUses(items, left, using);

    const change = (key: number, to: Partial<Draft>) =>
        setDrafts(drafts.map((d) => (d.key === key ? { ...d, ...to } : d)));
    /** `count` numbers that no line or unit has yet. */
    const numbers = (count: number) => {
        setNext(next + count);

        return Array.from({ length: count }, (_, i) => next + i);
    };
    const setQuantity = (line: CounterLine, quantity: string) => {
        const count = Math.min(Number.parseInt(quantity, 10) || 0, MOST_UNITS);
        const more = Math.max(count - line.units.length, 0);
        change(line.key, {
            quantity,
            units: [...line.units, ...numbers(more)],
        });
    };
    const add = (item: CounterItem) => {
        const picks = picksFrom(left, item);

        if (!picks) {
            return;
        }

        const line = lineLike(lines, item, picks);

        if (line) {
            setQuantity(line, String(line.count + 1));

            return;
        }

        const [key, unit] = numbers(2);
        setDrafts([
            ...drafts,
            {
                key,
                item_id: item.id,
                quantity: '1',
                picks,
                choices: choiceNames(item.parts ?? []),
                units: [unit],
            },
        ]);
    };
    /** Takes `units` off from the place `at`, which leaves `count` of them. */
    const cut = (
        line: CounterLine,
        at: number,
        units: number,
        count: number,
    ) => {
        const gone = line.units.slice(at, at + units);
        change(line.key, {
            quantity: String(count),
            units: line.units.toSpliced(at, units),
        });

        if (line.askers.length > 0 && gone.length > 0) {
            const text = `${goneName(line, at, gone.length)} removed`;
            setRemoved({ line: line.key, at, units: gone, text });
        }
    };
    /** Takes off the unit at `at`; the ones after it move up. */
    const takeOff = (line: CounterLine, at: number) =>
        cut(line, at, 1, line.count - 1);
    /** The quantity is typed: what is over goes now. */
    const settle = (line: CounterLine) => {
        const over = line.units.length - line.count;

        if (line.count > 0 && over > 0) {
            cut(line, line.count, over, line.count);
        }
    };
    /** Takes off the whole line; with add-ons it can come back. */
    const remove = (key: number) => {
        const place = lines.findIndex((l) => l.key === key);
        const line = lines[place];
        const units = line.units.slice(0, line.count);
        setDrafts(drafts.filter((d) => d.key !== key));

        if (line.addOns.length > 0) {
            setRemoved({
                line: key,
                at: 0,
                units,
                text: `${goneName(line, 0, units.length)} removed`,
                whole: { draft: drafts[place], place },
            });
        }
    };
    /** Where what was removed comes back: its line, or one that took the place of it. */
    const undone = lines.find((l) =>
        removed?.whole
            ? lineLike(
                  [l],
                  { id: removed.whole.draft.item_id },
                  removed.whole.draft.picks,
              )
            : l.key === removed?.line,
    );
    const undo = () => {
        if (!removed) {
            return;
        }

        const { at, units, whole } = removed;

        if (undone) {
            change(undone.key, {
                quantity: String(undone.count + units.length),
                units: undone.units.toSpliced(
                    Math.min(at, undone.count),
                    0,
                    ...units,
                ),
            });
        } else if (whole) {
            setDrafts(drafts.toSpliced(whole.place, 0, whole.draft));
        }

        setRemoved(undefined);
    };
    /** Another item or other picks for the line; one that is then like it goes into it. */
    const become = (
        line: CounterLine,
        to: Partial<Pick<Draft, 'item_id' | 'picks'>>,
    ) => {
        const { item_id, picks, choices } = { ...line, ...to };
        const others = lines.filter((l) => l !== line);
        const same = lineLike(others, { id: item_id }, picks);
        const joined = same && {
            quantity: String(line.count + same.count),
            units: [line, same].flatMap((l) => l.units.slice(0, l.count)),
        };

        setDrafts(
            drafts
                .filter((d) => d.key !== same?.key)
                .map((d) =>
                    d.key === line.key
                        ? { ...d, item_id, picks, choices, ...joined }
                        : d,
                ),
        );
    };
    /** Picks `product` in the choice at `at`. */
    const pick = (line: CounterLine, at: number, product: string) =>
        become(line, {
            picks: line.picks.map((p, i) => (i === at ? product : p)),
        });
    /** Another variant of the same item; the add-ons that it is not offered come off (025 AS2-6). */
    const changeVariant = (line: CounterLine, variant: CounterItem) => {
        comingOff(line, variant).forEach(({ item }) =>
            addOns.set(
                line.units,
                item.id,
                line.units.map(() => 0),
            ),
        );
        become(line, { item_id: variant.id });
    };

    const pieces = lines.flatMap(namedPieces);
    /** What counts for one more of `addOn` in the line, besides what the line has of it. */
    const addOnLimits = (line: CounterLine, addOn: CounterItem): Limits => {
        const each = eachHas(line, addOn);
        const inSale = taken
            .filter(({ item_id }) => item_id === addOn.id)
            .reduce((n, { quantity }) => n + quantity, 0);

        return {
            oneOnly: addOn.one_only ?? false,
            onHand: addOn.on_hand,
            elsewhere: inSale - each.reduce((n, h) => n + h, 0),
            rowsElsewhere:
                lines.reduce((n, l) => n + l.addOns.length, 0) -
                each.filter((h) => h > 0).length,
        };
    };
    /** Marks the photos that the server did not take, in the lines as they were sent. */
    const refusePhotos = (errors: Partial<Record<string, string>>) =>
        lines.forEach((l, i) =>
            l.askers.forEach(({ part, pieces }) => {
                const at = part === null ? '' : `.parts.${part}`;
                refuse(pieces, (k) => errors[`lines.${i}${at}.photos.${k}`]);
            }),
        );

    return {
        lines,
        /** What the shop sells: without the products that are only used. */
        forSale,
        /** A wash, a dry or a tracked service makes an order. */
        makesOrder: sold.some(
            ({ kind, tracked }) =>
                kind === 'washer' || kind === 'dryer' || tracked,
        ),
        /** One name is asked for the whole sale, by the strictest of what is in it (021 AS3-4). */
        asksName: strictest(sold.map((item) => item.asks_name)),
        /** Every choice has its pick. */
        picked: lines.every((l) => !l.picks.includes('')),
        /** Whether one more of `item` can be sold. */
        canAdd: (item: CounterItem) => picksFrom(left, item) !== null,
        /** Whether the line can have one more. */
        hasMore: (line: CounterLine) => hasAll(left, itemsIn(line, 1)),
        /** Whether there is enough of `product` for the choice at `at` in every package of the line. */
        canPick: (line: CounterLine, at: number, product: string) => {
            const each = line.item?.parts?.filter(isChoice)[at]?.quantity ?? 1;

            return (
                line.picks[at] === product ||
                has(left, { item_id: product, quantity: each * line.count })
            );
        },
        /** Whether there is enough of `variant` for the whole line. */
        canBecome: (line: CounterLine, variant: CounterItem) =>
            line.item_id === variant.id ||
            has(left, { item_id: variant.id, quantity: line.count }),
        /** What there is not enough of; null when all is on hand. */
        shortage: shortage(items, taken),
        /** What it uses more of than is left, which does not stop it. */
        short: shortSupplies(items, left, using),
        /** The units that are left of `item` after all that is sold and used. */
        leftOf: (item: CounterRow) => afterUses.get(item.id) ?? null,
        /** Which single item still needs its photo; null for none. */
        missing: pieces.find(isWaiting)?.name ?? null,
        /** A photo is on its way. */
        adding: pieces.some(({ taken }) => taken.adding > 0),
        /** As shown; the server adds it up again from its own prices. */
        totalMinor: lines.reduce((sum, l) => sum + l.minor + l.addOnsMinor, 0),
        /** The units of all of `items` in the sale. */
        count: (...items: CounterItem[]) =>
            lines
                .filter((l) => items.some(({ id }) => id === l.item_id))
                .reduce((sum, l) => sum + l.count, 0),
        /** What was last taken off, for as long as its line is there. */
        removed: undone || removed?.whole ? removed?.text : undefined,
        undo,
        add,
        setQuantity,
        settle,
        takeOff,
        take,
        refusePhotos,
        pick,
        changeVariant,
        addOnLimits,
        /** `has` is how many of `addOn` each single item of the line has. */
        setAddOn: (line: CounterLine, addOn: CounterItem, has: number[]) =>
            addOns.set(line.units.slice(0, line.count), addOn.id, has),
        /** The photos of these single items go, and what was said about them. */
        erase: (keys: string[]) =>
            keys.forEach((key) => take(key, () => NOTHING)),
        remove,
        clear: () => {
            setDrafts([]);
            setRemoved(undefined);
        },
        /** The lines as the server takes them. */
        sent: () => ({ lines: lines.map(sentLine) }),
    };
}
