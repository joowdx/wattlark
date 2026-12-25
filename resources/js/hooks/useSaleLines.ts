import { useState } from 'react';
import { strictest } from '@/lib/asks';
import {
    isMissing,
    MOST_IN_A_SALE,
    NOTHING,
    photoFields,
} from '@/lib/linePhotos';
import type { Taken } from '@/lib/linePhotos';
import {
    choiceNames,
    lineLike,
    partsSold,
    presentPicks,
    usualPicks,
} from '@/lib/packages';
import type { PartSold } from '@/lib/packages';
import type { CounterItem } from '@/types';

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
    /** The photos of each item in it that has any, by its id. */
    taken: Partial<Record<string, Taken>>;
};

/** An item in a line that asks for a photo, or that has one from when it did. */
export type Asker = {
    item: CounterItem;
    taken: Taken;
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
    units: number;
    minor: number;
};

/** The lines of a sale being rung up from `items` (011 AS4-1, 018 US2). */
export function useSaleLines(items: CounterItem[]) {
    const [drafts, setDrafts] = useState<Draft[]>([]);
    const [next, setNext] = useState(0);
    const byId = new Map(items.map((item) => [item.id, item]));
    const lines = drafts.map((draft): CounterLine => {
        const item = byId.get(draft.item_id);
        const parts = item?.parts ?? [];
        const picks = presentPicks(parts, draft.choices, draft.picks);
        const units = Number.parseInt(draft.quantity, 10) || 0;
        const inOne = partsSold(parts, picks);
        const places = item?.parts
            ? inOne.map((p, part) => ({ item: byId.get(p.item_id), part }))
            : [{ item, part: null }];

        return {
            ...draft,
            item,
            picks,
            choices: choiceNames(parts),
            parts: inOne,
            askers: places.flatMap(({ item, part }) => {
                const taken = (item && draft.taken[item.id]) ?? NOTHING;
                const shown =
                    item &&
                    (item.asks_photo !== 'no' || taken.photos.length > 0);

                return shown ? [{ item, taken, part }] : [];
            }),
            units,
            minor: units * (item?.price.minor ?? 0),
        };
    });
    /** What is in the sale: each line's item, or for a package what is in it. */
    const sold = lines
        .flatMap((l): { item_id: string }[] =>
            l.parts.length > 0 ? l.parts : [l],
        )
        .flatMap(({ item_id }) => byId.get(item_id) ?? []);

    const change = (key: number, to: Partial<Draft>) =>
        setDrafts(drafts.map((d) => (d.key === key ? { ...d, ...to } : d)));
    const addLine = (item: CounterItem) => {
        setDrafts([
            ...drafts,
            {
                key: next,
                item_id: item.id,
                quantity: '1',
                picks: usualPicks(item.parts ?? []),
                choices: choiceNames(item.parts ?? []),
                taken: {},
            },
        ]);
        setNext(next + 1);
    };
    const add = (item: CounterItem) => {
        const line = lineLike(lines, item, usualPicks(item.parts ?? []));

        if (line) {
            change(line.key, { quantity: String(line.units + 1) });
        } else {
            addLine(item);
        }
    };
    /** Changes what is taken for `item` in a line, by then: a photo comes back while others are typed. */
    const take = (
        key: number,
        item: CounterItem,
        to: (taken: Taken) => Taken,
    ) =>
        setDrafts((now) =>
            now.map((d) =>
                d.key === key
                    ? {
                          ...d,
                          taken: {
                              ...d.taken,
                              [item.id]: to(d.taken[item.id] ?? NOTHING),
                          },
                      }
                    : d,
            ),
        );
    /** Picks `product` in the choice at `at`; a line that then has the same picks goes into this one. */
    const pick = (line: CounterLine, at: number, product: string) => {
        const picks = line.picks.map((p, i) => (i === at ? product : p));
        const others = lines.filter((l) => l !== line);
        // Lines that ask for photos stay apart: each is of other things.
        const same =
            line.askers.length === 0
                ? lineLike(others, { id: line.item_id }, picks)
                : undefined;
        const quantity = same ? String(line.units + same.units) : line.quantity;

        setDrafts(
            drafts
                .filter((d) => d.key !== same?.key)
                .map((d) =>
                    d.key === line.key
                        ? { ...d, picks, choices: line.choices, quantity }
                        : d,
                ),
        );
    };

    const askers = lines.flatMap((l) => l.askers);
    /** The lines as the server takes them, with the prices and the parts that were shown. */
    const sent = () => {
        const photos: File[] = [];
        const linesSent = lines.map((l) => {
            const photosOf = (part: number | null) => {
                const asker = l.askers.find((a) => a.part === part);

                return (
                    asker &&
                    photoFields(asker.item.asks_photo, asker.taken, photos)
                );
            };

            return {
                item_id: l.item_id,
                quantity: l.units,
                shown_minor: l.item?.price.minor ?? 0,
                ...photosOf(null),
                ...(l.parts.length > 0 && {
                    parts: l.parts.map((p, i) => ({ ...p, ...photosOf(i) })),
                }),
            };
        });

        return { lines: linesSent, ...(photos.length > 0 && { photos }) };
    };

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
        /** No photo is missing or on its way. */
        photographed: !askers.some(
            ({ item, taken }) =>
                taken.adding || isMissing(item.asks_photo, taken),
        ),
        /** It has as many photos as one can hold, with those on their way. */
        full:
            askers.reduce(
                (sum, { taken }) =>
                    sum + taken.photos.length + (taken.adding ? 1 : 0),
                0,
            ) >= MOST_IN_A_SALE,
        /** As shown; the server adds it up again from its own prices. */
        totalMinor: lines.reduce((sum, l) => sum + l.minor, 0),
        /** The units of `item` in the sale. */
        count: (item: CounterItem) =>
            lines
                .filter((l) => l.item_id === item.id)
                .reduce((sum, l) => sum + l.units, 0),
        add,
        addLine,
        change,
        take,
        pick,
        remove: (key: number) => setDrafts(drafts.filter((d) => d.key !== key)),
        clear: () => setDrafts([]),
        sent,
    };
}
