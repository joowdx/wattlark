import { useState } from 'react';
import { strictest } from '@/lib/asks';
import { usePieces } from '@/hooks/usePieces';
import { isMissing, photoFields, pieceName } from '@/lib/linePhotos';
import type { Piece } from '@/lib/linePhotos';
import {
    choiceNames,
    isChoice,
    lineLike,
    partsSold,
    presentPicks,
    times,
} from '@/lib/packages';
import type { PartSold } from '@/lib/packages';
import { has, hasAll, picksFrom, shortage, unitsLeft } from '@/lib/unitsLeft';
import type { CounterItem } from '@/types';

/** The most that the server takes in one line. */
const MOST_UNITS = 999;

/** A line as it is kept; its item and prices are those that the page has now. */
type Draft = {
    key: number;
    item_id: string;
    /** As typed. */
    quantity: string;
    /** The product picked in each choice of a package, in their order; empty when it is gone. */
    picks: string[];
    /** The names of those choices when they were picked in. */
    choices: string[];
    /**
     * A number for each unit, which it keeps while others go. While a smaller quantity is typed the
     * last ones stay here, so that their photos are not lost on the way from 12 to 13.
     */
    units: number[];
};

/** An item in a line that asks for photos, or that has some from when it did. */
export type Asker = {
    item: CounterItem;
    /** Its single items in all units of the line. */
    pieces: Piece[];
    /** Its place among the parts of a package; null for an item sold by itself. */
    part: number | null;
};

/** A line of the sale being rung up. */
export type CounterLine = Draft & {
    /** Missing once it left the price list. */
    item: CounterItem | undefined;
    /** What is in one package; empty for any other item. */
    parts: PartSold[];
    askers: Asker[];
    count: number;
    minor: number;
};

/** What was last taken off a line, to bring it back. */
type Removed = { line: number; at: number; units: number[]; text: string };

/** The lines of a sale being rung up from `items` (011 AS4-1, 018 US2). */
export function useSaleLines(items: CounterItem[]) {
    const [drafts, setDrafts] = useState<Draft[]>([]);
    const [next, setNext] = useState(0);
    const [removed, setRemoved] = useState<Removed>();
    const { piecesOf, change: take, refuse } = usePieces();
    const byId = new Map(items.map((item) => [item.id, item]));
    const lines = drafts.map((draft): CounterLine => {
        const item = byId.get(draft.item_id);
        const parts = item?.parts ?? [];
        const picks = presentPicks(parts, draft.choices, draft.picks);
        const count = Number.parseInt(draft.quantity, 10) || 0;
        const inOne = partsSold(parts, picks);
        const places = item?.parts
            ? inOne.map((p, part) => ({ ...p, part }))
            : [{ item_id: draft.item_id, quantity: 1, part: null }];
        const sold = draft.units.slice(0, count);

        return {
            ...draft,
            item,
            picks,
            choices: choiceNames(parts),
            parts: inOne,
            askers: places.flatMap(({ item_id, quantity, part }) => {
                const item = byId.get(item_id);
                const pieces = piecesOf(item_id, sold, quantity);
                const shown =
                    item &&
                    (item.asks_photo !== 'no' ||
                        pieces.some(({ taken }) => taken.photos.length > 0));

                return shown ? [{ item, pieces, part }] : [];
            }),
            count,
            minor: count * (item?.price.minor ?? 0),
        };
    });
    /** What is in the sale: each line's item, or for a package what is in it. */
    const sold = lines
        .flatMap((l): { item_id: string }[] =>
            l.parts.length > 0 ? l.parts : [l],
        )
        .flatMap(({ item_id }) => byId.get(item_id) ?? []);

    const taken = lines.flatMap((l) => itemsIn(l, l.count));
    const left = unitsLeft(items, taken);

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

        if (line.item && line.askers.length > 0 && gone.length > 0) {
            const text = `${goneName(line.item, at, gone.length)} removed`;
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
    const undone = lines.find((l) => l.key === removed?.line);
    const undo = () => {
        if (undone && removed) {
            const { at, units } = removed;
            change(undone.key, {
                quantity: String(undone.count + units.length),
                units: undone.units.toSpliced(
                    Math.min(at, undone.count),
                    0,
                    ...units,
                ),
            });
            setRemoved(undefined);
        }
    };
    /** Picks `product` in the choice at `at`; a line that then has the same picks goes into this one. */
    const pick = (line: CounterLine, at: number, product: string) => {
        const picks = line.picks.map((p, i) => (i === at ? product : p));
        const others = lines.filter((l) => l !== line);
        const same = lineLike(others, { id: line.item_id }, picks);
        const joined = same && {
            quantity: String(line.count + same.count),
            units: [line, same].flatMap((l) => l.units.slice(0, l.count)),
        };

        setDrafts(
            drafts
                .filter((d) => d.key !== same?.key)
                .map((d) =>
                    d.key === line.key
                        ? { ...d, picks, choices: line.choices, ...joined }
                        : d,
                ),
        );
    };

    const pieces = lines.flatMap((l) =>
        l.askers.flatMap(({ item, pieces, part }) =>
            pieces.map(({ taken }, at) => ({
                taken,
                asks: item.asks_photo,
                name: () =>
                    pieceName(
                        item.name,
                        at,
                        pieces.length,
                        part === null ? undefined : l.item?.name,
                    ),
            })),
        ),
    );
    const missing = pieces.find((p) => isMissing(p.asks, p.taken));
    /** The lines as the server takes them, with the prices and the parts that were shown. */
    const sent = () => ({
        lines: lines.map((l) => {
            const photosOf = (part: number | null) => {
                const asker = l.askers.find((a) => a.part === part);

                return (
                    asker && photoFields(asker.item.asks_photo, asker.pieces)
                );
            };

            return {
                item_id: l.item_id,
                quantity: l.count,
                shown_minor: l.item?.price.minor ?? 0,
                ...photosOf(null),
                ...(l.parts.length > 0 && {
                    parts: l.parts.map((p, i) => ({ ...p, ...photosOf(i) })),
                }),
            };
        }),
    });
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
        /** What there is not enough of; null when all is on hand. */
        shortage: shortage(items, taken),
        /** Which single item still needs its photo; null for none. */
        missing: missing?.name() ?? null,
        /** A photo is on its way. */
        adding: pieces.some(({ taken }) => taken.adding > 0),
        /** As shown; the server adds it up again from its own prices. */
        totalMinor: lines.reduce((sum, l) => sum + l.minor, 0),
        /** The units of `item` in the sale. */
        count: (item: CounterItem) =>
            lines
                .filter((l) => l.item_id === item.id)
                .reduce((sum, l) => sum + l.count, 0),
        /** What was last taken off, for as long as its line is there. */
        removed: undone && removed?.text,
        undo,
        add,
        setQuantity,
        settle,
        takeOff,
        take,
        refusePhotos,
        pick,
        remove: (key: number) => setDrafts(drafts.filter((d) => d.key !== key)),
        clear: () => setDrafts([]),
        sent,
    };
}

/** The items in `count` of the line. */
const itemsIn = (line: CounterLine, count: number): PartSold[] =>
    line.parts.length > 0
        ? line.parts.map((p) => ({ ...p, quantity: p.quantity * count }))
        : [{ item_id: line.item_id, quantity: count }];

/** "Helmet cleaning 2", or for more of them or for a package how many. */
const goneName = (item: CounterItem, at: number, units: number) =>
    units > 1
        ? times(units, item.name)
        : item.parts
          ? item.name
          : `${item.name} ${at + 1}`;
