import { useState } from 'react';
import { strictest } from '@/lib/asks';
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
};

/** A line of the sale being rung up. */
export type CounterLine = Draft & {
    /** Missing once it left the price list. */
    item: CounterItem | undefined;
    /** What is in one package; empty for any other item. */
    parts: PartSold[];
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

        return {
            ...draft,
            item,
            picks,
            choices: choiceNames(parts),
            parts: partsSold(parts, picks),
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
    const add = (item: CounterItem) => {
        const picks = usualPicks(item.parts ?? []);
        const line = lineLike(lines, item, picks);

        if (line) {
            change(line.key, { quantity: String(line.units + 1) });

            return;
        }

        setDrafts([
            ...drafts,
            {
                key: next,
                item_id: item.id,
                quantity: '1',
                picks,
                choices: choiceNames(item.parts ?? []),
            },
        ]);
        setNext(next + 1);
    };
    /** Picks `product` in the choice at `at`; a line that then has the same picks goes into this one. */
    const pick = (line: CounterLine, at: number, product: string) => {
        const picks = line.picks.map((p, i) => (i === at ? product : p));
        const others = lines.filter((l) => l !== line);
        const same = lineLike(others, { id: line.item_id }, picks);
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

    return {
        lines,
        /** Only a wash or a dry makes an order. */
        laundry: sold.some(({ kind }) => kind === 'washer' || kind === 'dryer'),
        /** One name is asked for the whole sale, by the strictest of what is in it (021 AS3-4). */
        asksName: strictest(sold.map((item) => item.asks_name)),
        /** Every choice has its pick. */
        picked: lines.every((l) => !l.picks.includes('')),
        /** As shown; the server adds it up again from its own prices. */
        totalMinor: lines.reduce((sum, l) => sum + l.minor, 0),
        /** The units of `item` in the sale. */
        count: (item: CounterItem) =>
            lines
                .filter((l) => l.item_id === item.id)
                .reduce((sum, l) => sum + l.units, 0),
        add,
        change,
        pick,
        remove: (key: number) => setDrafts(drafts.filter((d) => d.key !== key)),
        clear: () => setDrafts([]),
        /** The lines as the server takes them, with the prices and the parts that were shown. */
        sent: () =>
            lines.map((l) => ({
                item_id: l.item_id,
                quantity: l.units,
                shown_minor: l.item?.price.minor ?? 0,
                ...(l.parts.length > 0 && { parts: l.parts }),
            })),
    };
}
