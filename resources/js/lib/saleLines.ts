import { costMinor, takenNow } from '@/lib/addOns';
import type { AddOnsOf, TakenAddOn } from '@/lib/addOns';
import { strictest } from '@/lib/asks';
import { isMissing, photoFields, pieceName } from '@/lib/linePhotos';
import type { AskedPiece, Piece } from '@/lib/linePhotos';
import {
    choiceNames,
    isChoice,
    partsSold,
    presentPicks,
    times,
} from '@/lib/packages';
import type { PartSold } from '@/lib/packages';
import { valueNames } from '@/lib/families';
import type { UsingLine } from '@/lib/uses';
import type { Family } from '@/lib/variants';
import type { CounterItem, CounterRow } from '@/types';

/** A product that is not sold is among the items only for what a sale uses of it (027). */
export const isForSale = (item: CounterRow): item is CounterItem =>
    item.sold !== 'not_sold' && item.price !== null;

/** A line as it is kept; its item and prices are those that the page has now. */
export type Draft = {
    key: number;
    item_id: string;
    /** As typed. */
    quantity: string;
    /** What is picked in each choice of a package, in their order; empty when it is gone. */
    picks: string[];
    /** The names of those choices when they were picked in. */
    choices: string[];
    /**
     * A number for each unit, which it keeps while others go. While a smaller quantity is typed the
     * last ones stay here, so that their photos and add-ons are not lost on the way from 12 to 13.
     */
    units: number[];
};

/** An item in a line that asks for photos, has some from when it did, or offers add-ons. */
export type Asker = {
    item: CounterItem;
    /** Its single items in all units of the line. */
    pieces: AskedPiece[];
    /** Its place among the parts of a package; null for what the line sells. */
    part: number | null;
};

/** An add-on that the variant of the line cannot have, and the values that it is not for (024 AS2-18). */
export type RefusedAddOn = { item: CounterItem; values: string[] };

/** A line of the sale being rung up. */
export type CounterLine = Draft & {
    /** Missing once it left the price list. */
    item: CounterItem | undefined;
    /** What its item is a variant of. */
    family: Family | undefined;
    /** What is in one package; empty for any other item. */
    parts: PartSold[];
    askers: Asker[];
    count: number;
    /** What the add-ons can be, in the owner's order. */
    offered: CounterItem[];
    refused: RefusedAddOn[];
    /** In the order of the single items. */
    addOns: TakenAddOn[];
    /** Without the add-ons. */
    minor: number;
    addOnsMinor: number;
};

/** What was taken for the single items `each` times in each of the units, by the name `of` their item. */
type PiecesOf = (of: string, units: number[], each: number) => Piece[];

/** What the shop sells now, by its id. */
export type OnSale = {
    items: Map<string, CounterItem>;
    families: Map<string, Family>;
};

/** `draft` with what the shop sells now. */
export function lineNow(
    draft: Draft,
    { items: byId, families }: OnSale,
    piecesOf: PiecesOf,
    addOnsOf: (unit: number) => AddOnsOf,
): CounterLine {
    const item = byId.get(draft.item_id);
    const family = families.get(item?.family ?? '');
    const parts = item?.parts ?? [];
    const picks = presentPicks(parts, draft.choices, draft.picks);
    const count = Number.parseInt(draft.quantity, 10) || 0;
    const units = draft.units.slice(0, count);
    const inOne = partsSold(parts, picks);
    const sold = (item?.add_ons ?? []).flatMap(({ id, not_for }) => {
        const addOn = byId.get(id);

        return addOn ? [{ item: addOn, not_for }] : [];
    });
    const offered = sold
        .filter(({ not_for }) => not_for.length === 0)
        .map(({ item }) => item);
    const refused = sold
        .filter(({ not_for }) => not_for.length > 0)
        .map(({ item, not_for }) => ({
            item,
            values: valueNames(family, not_for),
        }));
    const addOns = units.flatMap((unit, i) =>
        takenNow(addOnsOf(unit), offered, i + 1),
    );

    // The photos stay when another variant is picked.
    const own = item?.family ?? draft.item_id;
    const ownPieces = piecesOf(own, units, 1).map((piece, i) => ({
        ...piece,
        asks: strictest([
            item?.asks_photo ?? 'no',
            ...addOns
                .filter((a) => a.piece === i + 1)
                .map((a) => a.item.asks_photo),
        ]),
    }));
    const partPieces = inOne.map(({ item_id, quantity }, part) => {
        const partItem = byId.get(item_id);
        // The photos of a choice stay when another is picked, and two choices can have the same pick.
        const of = isChoice(parts[part])
            ? `choice ${parts[part].name}`
            : item_id;

        return {
            item: partItem,
            part,
            pieces: piecesOf(of, units, quantity).map((piece) => ({
                ...piece,
                asks: partItem?.asks_photo ?? ('no' as const),
            })),
        };
    });
    const askers = [
        { item, part: null, pieces: ownPieces },
        ...partPieces,
    ].flatMap(({ item, part, pieces }): Asker[] =>
        item && (pieces.some(isShown) || (part === null && sold.length > 0))
            ? [{ item, part, pieces }]
            : [],
    );

    return {
        ...draft,
        item,
        family,
        picks,
        choices: choiceNames(parts),
        parts: inOne,
        askers,
        count,
        offered,
        refused,
        addOns,
        minor: count * (item?.price.minor ?? 0),
        addOnsMinor: costMinor(
            addOns.map(({ item, quantity }) => ({
                quantity,
                price_minor: item.price.minor,
            })),
        ),
    };
}

/** Whether there are add-ons for its item, also when this variant can have none of them. */
export const hasAddOns = ({ offered, refused }: CounterLine) =>
    offered.length + refused.length > 0;

/** It asks for a photo, or has one from when it did. */
export const isShown = ({ asks, taken }: AskedPiece) =>
    asks !== 'no' || taken.photos.length > 0;

/** The items of `count` of the line, without its add-ons. */
export const itemsIn = (line: CounterLine, count: number): PartSold[] =>
    line.parts.length > 0
        ? line.parts.map((p) => ({ ...p, quantity: p.quantity * count }))
        : [{ item_id: line.item_id, quantity: count }];

/** All that leaves the stock with the line. */
export const takenIn = (line: CounterLine): PartSold[] => [
    ...itemsIn(line, line.count),
    ...line.addOns.map(({ item, quantity }) => ({
        item_id: item.id,
        quantity,
    })),
];

/** The line for what it uses beside that. */
export const usingLine = (line: CounterLine): UsingLine => ({
    item_id: line.item_id,
    quantity: line.count,
    parts: line.parts,
    add_ons: line.addOns.map(({ item, quantity }) => ({
        item_id: item.id,
        quantity,
    })),
});

/** Every single item of the line that asks for a photo or has one, with its name. */
export const namedPieces = (line: CounterLine) =>
    line.askers.flatMap(({ item, pieces, part }) =>
        pieces.map((piece, at) => ({
            ...piece,
            part,
            at,
            name: pieceName(
                item.name,
                at,
                pieces.length,
                part === null ? undefined : line.item?.name,
            ),
        })),
    );

/** The line as the server takes it, with the prices, the parts and the add-ons that were shown. */
export function sentLine(line: CounterLine) {
    const askerOf = (part: number | null) =>
        line.askers.find((a) => a.part === part);
    const photosOf = (part: number | null) => {
        const asker = askerOf(part);

        return asker && photoFields(asker.item.asks_photo, asker.pieces);
    };
    /** Why there is no photo is on the add-on only when the item itself does not need one. */
    const skipped = ({ piece, item }: TakenAddOn) =>
        item.asks_photo === 'required' &&
        line.item?.asks_photo !== 'required' &&
        askerOf(null)?.pieces[piece - 1].taken.photos.length === 0;

    return {
        item_id: line.item_id,
        quantity: line.count,
        shown_minor: line.item?.price.minor ?? 0,
        ...photosOf(null),
        ...(line.parts.length > 0 && {
            parts: line.parts.map((p, i) => ({ ...p, ...photosOf(i) })),
        }),
        ...(line.addOns.length > 0 && {
            add_ons: line.addOns.map((a) => ({
                piece: a.piece,
                item_id: a.item.id,
                quantity: a.quantity,
                shown_minor: a.item.price.minor,
                tracked: a.item.tracked,
                asks_photo: a.item.asks_photo,
                asks_name: a.item.asks_name,
                ...(skipped(a) && { skip_photo: true }),
            })),
        }),
    };
}

/** A single item that still needs its photo. */
export const isWaiting = ({ asks, taken }: AskedPiece) =>
    isMissing(asks, taken);

/** "Helmet cleaning 2"; how many for more of them, and no number where the rows have none. */
export const goneName = (line: CounterLine, at: number, units: number) => {
    const name = line.item?.name ?? '';
    const numbered =
        line.units.length > 1 && line.askers.some(({ part }) => part === null);

    return units > 1
        ? times(units, name)
        : numbered
          ? `${name} ${at + 1}`
          : name;
};

/** How many of `addOn` each single item of the line has. */
export const eachHas = (line: CounterLine, addOn: CounterItem): number[] =>
    Array.from(
        { length: line.count },
        (_, i) =>
            line.addOns.find((a) => a.piece === i + 1 && a.item.id === addOn.id)
                ?.quantity ?? 0,
    );
