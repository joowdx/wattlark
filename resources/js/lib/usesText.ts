import { namesText } from '@/lib/meters';
import { amountText } from '@/lib/packs';
import type { CatalogueItem, LeftOut, NamedUse, StockEntryRow } from '@/types';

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

/** Under a product that is not sold. */
export const usersText = (users: number) =>
    users === 0
        ? 'Nothing uses it yet'
        : `Used by ${users} ${users === 1 ? 'service' : 'services'}`;

/** Before a product that `users` use is retired. */
export const noMoreText = (users: string[]) =>
    users.length === 1
        ? `${users[0]} uses it. It will use it no more.`
        : `${namesText(users)} use it. They will use it no more.`;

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
