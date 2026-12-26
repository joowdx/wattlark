import { moneyText } from '@/lib/money';
import type { CatalogueItem, CounterItem, PackagePart } from '@/types';

// What is in a package and what it costs separately (018 US1), and what is in one that is sold
// (US2). The parts name items of the price list, whose present names and prices count.

type Named = Pick<CatalogueItem, 'id' | 'name'>;

const nameOf = (id: string, items: Named[]) =>
    items.find((item) => item.id === id)?.name ?? '';

export const times = (quantity: number, name: string) =>
    `${quantity}\u00a0×\u00a0${name}`;

/** A part in the form; its key stays while others are added and removed. */
export type DraftPart = PackagePart & { key: number };

let drafted = 0;

export const draft = (part: PackagePart): DraftPart => ({
    ...part,
    key: ++drafted,
});

export const fixedPart = (item: string, quantity = 1): PackagePart => ({
    name: null,
    quantity,
    items: [item],
    usual: item,
});

/** One of several products, picked at the sale (US3). */
export type ChoicePart = PackagePart & { name: string };

export const isChoice = <P extends PackagePart>(
    part: P,
): part is P & ChoicePart => part.name !== null;

export const emptyChoice = (): PackagePart => ({
    name: '',
    quantity: 1,
    items: [],
    usual: null,
});

/** The products of a choice, with its usual one for as long as that is among them. */
export const ticked = (items: string[], usual: string | null) => ({
    items,
    usual: usual && items.includes(usual) ? usual : (items[0] ?? null),
});

/**
 * The parts as the server takes them. It takes a choice without a name for a fixed part: with no
 * usual one it refuses that, in words for the owner.
 */
export const sentParts = (parts: DraftPart[]): PackagePart[] =>
    parts.map(({ name, quantity, items, usual }) => ({
        name,
        quantity,
        items,
        usual: name?.trim() === '' ? null : usual,
    }));

/** The sum of the parts sold by themselves; a choice counts its usual product. */
export function separately(
    parts: PackagePart[],
    items: CatalogueItem[],
): number {
    const price = (id: string | null) =>
        items.find((item) => item.id === id)?.price?.minor ?? 0;

    return parts.reduce((sum, p) => sum + p.quantity * price(p.usual), 0);
}

/** `1 × Wash, 1 × Detergent (Ariel, Surf or Tide)`. */
export function contents(parts: PackagePart[], items: Named[]): string {
    const names = (part: PackagePart) =>
        part.items.map((id) => nameOf(id, items));
    const said = (part: PackagePart) =>
        isChoice(part)
            ? `${part.name} (${either(names(part))})`
            : names(part)[0];

    return parts.map((part) => times(part.quantity, said(part))).join(', ');
}

const either = (names: string[]) =>
    [names.slice(0, -1).join(', '), ...names.slice(-1)]
        .filter(Boolean)
        .join(' or ');

/** A typed price in cents, or null when the server would not read it (`Money::parse`). */
export const typedMinor = (typed: string): number | null =>
    /^\d+(\.\d{1,2})?$/.test(typed) ? Math.round(Number(typed) * 100) : null;

/** What the items cost beside the package's own price. */
export function difference(
    sum: number,
    price: number | null,
    currency: string,
): string {
    const cost = `The items cost ${moneyText(sum, currency)} separately`;

    if (price === null) {
        return `${cost}.`;
    }

    const apart = moneyText(Math.abs(sum - price), currency);

    return `${cost}, ${apart} ${sum > price ? 'more' : 'less'} than the package.`;
}

/** An item in one package of a sale: a fixed one, or the pick of a choice. */
export type PartSold = { item_id: string; quantity: number };

/** The usual product of each choice, in the order of the choices. */
export const usualPicks = (parts: PackagePart[]): string[] =>
    parts.filter(isChoice).map((p) => p.usual ?? '');

/** The names of the choices, in their order. */
export const choiceNames = (parts: PackagePart[]): string[] =>
    parts.filter(isChoice).map((p) => p.name);

/**
 * `picks`, made in the choices named `picked`, as the choices are now: empty where the choice is new or
 * no longer has the product.
 */
export const presentPicks = (
    parts: PackagePart[],
    picked: string[],
    picks: string[],
): string[] =>
    parts.filter(isChoice).map((p, i) => {
        const at = picked[i] === p.name ? i : picked.indexOf(p.name);

        return p.items.includes(picks[at]) ? picks[at] : '';
    });

/** What is in one package with `picks`, one for each choice. */
export function partsSold(parts: PackagePart[], picks: string[]): PartSold[] {
    const left = [...picks];

    return parts.map((part) => ({
        item_id: (isChoice(part) ? left.shift() : part.usual) ?? '',
        quantity: part.quantity,
    }));
}

/** The line that one more of `item` with `picks` goes into (018 research R8). */
export function lineLike<L extends { item_id: string; picks: string[] }>(
    lines: L[],
    { id }: Pick<CounterItem, 'id'>,
    picks: string[],
): L | undefined {
    return lines.find(
        (l) => l.item_id === id && l.picks.join() === picks.join(),
    );
}

/** `2 × Wash, Dry, Surf`, where there is little room. */
export const shortContents = (parts: PartSold[], items: Named[]): string =>
    parts
        .map(({ item_id, quantity }) => {
            const name = nameOf(item_id, items);

            return quantity === 1 ? name : times(quantity, name);
        })
        .join(', ');

/** `1 × Wash, 1 × Dry, 1 × Surf`, as it was sold. */
export const soldContents = (
    parts: { item_name: string; quantity: number }[],
): string => parts.map((p) => times(p.quantity, p.item_name)).join(', ');
