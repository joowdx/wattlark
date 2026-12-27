import { namesText } from '@/lib/meters';
import { amountText } from '@/lib/packs';
import type {
    CatalogueItem,
    LeftOut,
    NamedUse,
    StockEntryRow,
    UsedBy,
} from '@/types';

// What an item uses, in words for the owner (027).

/** What one variant uses, or the item itself without a name. */
export type UsingRow = { name?: string; uses?: NamedUse[] };

/** `1 sachet Ariel`, or `Shoe Cleaner: 20 ml Basic, 30 ml Deep` where the variants differ. */
export function usesTexts(rows: UsingRow[]): string[] {
    const products = new Map(
        rows.flatMap(({ uses = [] }) => uses.map((u) => [u.item_id, u])),
    );

    return [...products.values()].map(({ item_id, name, unit }) => {
        const amounts = rows.map((row) => ({
            of: row.name,
            amount: row.uses?.find((u) => u.item_id === item_id)?.amount ?? 0,
        }));

        if (amounts.every(({ amount }) => amount === amounts[0].amount)) {
            return `${amountText(amounts[0].amount, unit)} ${name}`;
        }

        const each = amounts
            .filter(({ amount }) => amount > 0)
            .map(({ of, amount }) => `${amountText(amount, unit)} ${of}`);

        return `${name}: ${each.join(', ')}`;
    });
}

/** `Ariel of Wash`. */
export function leftOutTexts(
    leftOut: LeftOut[],
    items: Pick<CatalogueItem, 'id' | 'name'>[],
): string[] {
    const nameOf = (id: string) => items.find((i) => i.id === id)?.name;

    return leftOut.flatMap(({ part, item_id }) => {
        const [product, of] = [nameOf(item_id), nameOf(part)];

        return product && of ? [`${product} of ${of}`] : [];
    });
}

/** An item that uses a product: its one row, or one for each variant. */
export type ProductUser = { id: string; name: string; rows: UsedBy[] };

/** The items that use a product, in their order; one with variants is there once. */
export function productUsers(rows: UsedBy[]): ProductUser[] {
    const users = new Map<string, ProductUser>();

    for (const row of rows) {
        const { id, name } = row.family ?? { id: row.item_id, name: row.name };
        const before = users.get(id)?.rows ?? [];
        users.set(id, { id, name, rows: [...before, row] });
    }

    return [...users.values()];
}

/** `2 sachet`, or `20 ml Basic, 30 ml Deep` of an item with variants. */
export const userAmountText = ({ rows }: ProductUser, unit: string | null) =>
    rows
        .map(({ amount, name, family }) =>
            family
                ? `${amountText(amount, unit)} ${variantName(name, family.name)}`
                : amountText(amount, unit),
        )
        .join(', ');

/** `Deep White` of `Shoe Cleaning, Deep, White`: without commas, as it stands in a list. */
export const variantName = (name: string, family: string) =>
    (name.startsWith(`${family}, `) ? name.slice(family.length + 2) : name)
        .split(', ')
        .join(' ');

/** Under a product that is not sold. */
export function usersText(rows: UsedBy[]): string {
    const users = productUsers(rows).length;

    return users === 0
        ? 'Nothing uses it yet'
        : `Used by ${users} ${users === 1 ? 'service' : 'services'}`;
}

/** Before a product that these items use is retired. */
export function noMoreText(rows: UsedBy[]): string {
    const names = productUsers(rows).map(({ name }) => name);

    return names.length === 1
        ? `${names[0]} uses it. It will use it no more.`
        : `${namesText(names)} use it. They will use it no more.`;
}

/** Which item used what an entry of the stock took or put back; null for any other entry. */
export function entryUseText({
    type,
    used_by_name,
}: StockEntryRow['entry']): string | null {
    if (!used_by_name) {
        return null;
    }

    return type === 'used'
        ? `By ${used_by_name}`
        : `Void, used by ${used_by_name}`;
}
