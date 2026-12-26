import { isChoice } from '@/lib/packages';
import { storedKey } from '@/lib/variantDraft';
import type { CatalogueItem, LeftOut, PackagePart, Use } from '@/types';

// What an item uses while the owner types it (027 US1), and what a package leaves out (US4).

const MOST = 100_000;

/** A variant in the form of an item; without variants there is one, the item itself. */
export type VariantRow = {
    key: string;
    name: string;
    /** The key of the stored one that it was made from, when it is new. */
    like?: string;
    /** Not on sale: it keeps its amount, and is not shown. */
    off?: boolean;
};

/** One product that the item uses, as typed. */
export type DraftUse = {
    item_id: string;
    /** One amount for all variants. */
    same: boolean;
    amount: string;
    /** By the key of the variant; one that is not there has `amount`. */
    each: Record<string, string>;
};

export type SentUse = {
    item_id: string;
    amount?: number;
    amounts?: (number | null)[];
};

export const newUse = (item_id: string): DraftUse => ({
    item_id,
    same: true,
    amount: '1',
    each: {},
});

export const amountOf = (
    { each, amount }: DraftUse,
    { key, like = key }: Pick<VariantRow, 'key' | 'like'>,
) => each[key] ?? each[like] ?? amount;

const usesNothing = (use: DraftUse, item: CatalogueItem) =>
    !use.same && isNothing(amountOf(use, { key: storedKey(item) }));

export const isNothing = (amount: string) => /^\s*0*\s*$/.test(amount);

/** What is stored, from the uses of each variant, or of the item itself as the only row. */
export function draftUses(rows: { key: string; uses?: Use[] }[]): DraftUse[] {
    const ids = new Set(
        rows.flatMap(({ uses = [] }) => uses.map(({ item_id }) => item_id)),
    );

    return [...ids].map((item_id) => {
        const amounts = rows.map(({ key, uses = [] }) => ({
            key,
            amount: uses.find((u) => u.item_id === item_id)?.amount ?? 0,
        }));
        const same = amounts.every((a) => a.amount === amounts[0].amount);

        return {
            item_id,
            same,
            amount: String(amounts.find((a) => a.amount > 0)?.amount),
            each: same
                ? {}
                : Object.fromEntries(
                      amounts.map(({ key, amount }) => [key, String(amount)]),
                  ),
        };
    });
}

/** What cannot be read is sent as what the server refuses, never as nothing. */
const sentAmount = (text: string) =>
    /^\d+$/.test(text.trim()) ? Math.min(Number(text), MOST + 1) : -1;

/** `variants` in the order in which they are sent; empty for an item without them. */
export const sentUses = (
    uses: DraftUse[],
    variants: VariantRow[] = [],
): SentUse[] =>
    uses.map((use) =>
        use.same || variants.length === 0
            ? { item_id: use.item_id, amount: sentAmount(use.amount) }
            : {
                  item_id: use.item_id,
                  amounts: variants.map((variant) => {
                      const text = amountOf(use, variant);

                      return text.trim() === '' ? null : sentAmount(text);
                  }),
              },
    );

/** A package that already holds a product, and what this item newly uses there (AS4-3). */
export type AskedPackage = {
    box: CatalogueItem;
    /** `a detergent` for a choice, else the name of the product. */
    holds: string;
    products: CatalogueItem[];
};

/** `rows` are the item's own rows in the price list, one for each variant. */
export function askedPackages(
    rows: CatalogueItem[],
    uses: DraftUse[],
    items: CatalogueItem[],
): AskedPackage[] {
    const byId = new Map(items.map((item) => [item.id, item]));

    return items.flatMap((box) => {
        const { parts = [], left_out = [] } = box;
        const inside = rows.filter(({ id }) =>
            parts.some((p) => p.items.includes(id)),
        );
        const isNew = (use: DraftUse) =>
            inside.some(
                (item) =>
                    !item.uses?.some((u) => u.item_id === use.item_id) &&
                    !usesNothing(use, item) &&
                    !isLeftOut(left_out, item.id, use.item_id),
            );
        const products = uses.flatMap((use) =>
            isNew(use) ? (byId.get(use.item_id) ?? []) : [],
        );
        const holding = (does: (product: CatalogueItem) => boolean) =>
            parts.find((p) =>
                p.items.some((id) => {
                    const item = byId.get(id);

                    return item?.kind === 'product' && does(item);
                }),
            );
        const part =
            holding((item) => products.includes(item)) ?? holding(() => true);

        return box.active && part && products.length > 0
            ? [{ box, holds: holdsText(part, byId), products }]
            : [];
    });
}

function holdsText(part: PackagePart, byId: Map<string, CatalogueItem>) {
    if (!isChoice(part)) {
        return byId.get(part.items[0])!.name;
    }

    const name = part.name.toLowerCase();

    return `${/^[aeiou]/.test(name) ? 'an' : 'a'} ${name}`;
}

export const isLeftOut = (leftOut: LeftOut[], part: string, product: string) =>
    leftOut.some((o) => o.part === part && o.item_id === product);

/** Without what was left out of a part that is no longer in the package. */
export const sentLeftOut = (
    leftOut: LeftOut[],
    parts: PackagePart[],
): LeftOut[] =>
    leftOut.filter(({ part }) => parts.some((p) => p.items.includes(part)));

export type UsingPart = {
    item: CatalogueItem;
    /** The choice in which it can be picked; null when it is always in the package. */
    choice: string | null;
};

/** The parts and picks that use something, each item once. */
export function usingParts(
    parts: PackagePart[],
    items: CatalogueItem[],
): UsingPart[] {
    const fixedFirst = [
        ...parts.filter((p) => !isChoice(p)),
        ...parts.filter(isChoice),
    ];
    const using = new Map<string, UsingPart>();

    for (const { name, items: ids } of fixedFirst) {
        for (const item of items.filter(({ id }) => ids.includes(id))) {
            if (item.uses?.length && !using.has(item.id)) {
                using.set(item.id, { item, choice: name });
            }
        }
    }

    return [...using.values()];
}
