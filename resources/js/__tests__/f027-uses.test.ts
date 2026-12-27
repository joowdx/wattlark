import { describe, expect, it } from 'vitest';
import { unitsLeft } from '@/lib/unitsLeft';
import { leftAfterUses, shortOf, usedBy } from '@/lib/uses';
import type { User, UsingLine } from '@/lib/uses';
import type { CounterRow } from '@/types';
import examples from '../../../tests/fixtures/uses.json';

const items: User[] = examples.items;
const sales = examples.sales.map((sale) => ({
    ...sale,
    lines: sale.lines as UsingLine[],
    stock: Object.entries(sale.on_hand).map(
        ([id, on_hand]) => ({ id, on_hand }) as CounterRow,
    ),
}));

const soldIn = (lines: UsingLine[]) =>
    lines.flatMap(({ parts = [], add_ons = [], ...line }) => [
        line,
        ...parts.map((part) => ({
            ...part,
            quantity: part.quantity * line.quantity,
        })),
        ...add_ons,
    ]);

// The server and the app read the same examples.
describe('f027 AS2-9 what a sale uses, and what it leaves', () => {
    it.each(sales)('$what', (sale) => {
        const used = usedBy(items, sale.lines);
        const toSell = unitsLeft(sale.stock, soldIn(sale.lines));

        expect(used).toEqual(sale.used);
        expect(Object.fromEntries(toSell)).toEqual(sale.left_to_sell);
        expect(Object.fromEntries(leftAfterUses(toSell, used))).toEqual(
            sale.left_after_uses,
        );
        expect(shortOf(toSell, used)).toEqual(sale.short);
    });

    it.each(sales)('refuses only what is sold: $what', (sale) => {
        const sold = sale.lines.flatMap((line) => [
            line.item_id,
            ...(line.parts ?? []).map((part) => part.item_id),
        ]);
        const toSell = unitsLeft(sale.stock, soldIn(sale.lines));
        const refused = [...toSell].filter(
            ([id, left]) => sold.includes(id) && left < 0,
        );
        expect(refused.map(([id]) => id)).toEqual(sale.refused);
    });
});
