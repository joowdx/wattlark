import { cleanup, render, screen, within } from '@testing-library/react';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import StockIndex from '@/pages/Stock/Index';
import StockShow from '@/pages/Stock/Show';
import type {
    ShopSummary,
    StockEntryRow,
    StockReport,
    StockRow,
} from '@/types';

// One product's entries (010 AS6-2): each shows its reason or note.

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@/components/SalesTabs', () => ({ default: () => null }));

vi.mock('@inertiajs/react', () => ({
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    router: {},
    useForm: (data: object) => ({
        data,
        errors: {},
        processing: false,
        transform: () => {},
    }),
    usePage: () => ({
        props: { currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' } },
    }),
}));

afterEach(cleanup);

const zero = { minor: 0, text: '₱0.00' };

const report: StockReport = {
    opening: 0,
    closing: 0,
    by_type: {},
    missing: 0,
    missing_value: zero,
    surplus: 0,
    surplus_value: zero,
};

function entryRow(
    entry: Partial<StockEntryRow['entry']>,
    more: Partial<StockEntryRow> = {},
): StockEntryRow {
    return {
        entry: {
            id: 'entry-1',
            item_id: 'item-1',
            type: 'stock_in',
            delta: 48,
            counted: null,
            expected: null,
            reason: null,
            note: null,
            reverses_id: null,
            sale_id: null,
            void_decision_id: null,
            ts_ms: 1_765_000_000_000,
            ...entry,
        },
        arrived_ms: 1_765_000_000_000,
        time_certain: true,
        variance: null,
        recorded_by: 'ana',
        device: null,
        package: null,
        with: null,
        reversed: false,
        reversible: false,
        ...more,
    };
}

function show(...row: Parameters<typeof entryRow>) {
    renderEntries([entryRow(...row)]);
}

function renderEntries(entries: StockEntryRow[]) {
    render(
        <StockShow
            shop={{ id: 'shop-1', time_zone: 'Asia/Manila' } as ShopSummary}
            item={{
                id: 'item-1',
                name: 'Detergent',
                unit: 'sachet',
                icon: 'detergent',
                colour: 0,
            }}
            filters={{ from: null, to: null }}
            fields={{}}
            report={report}
            entries={entries}
        />,
    );
}

describe('a stock entry', () => {
    it('stands in the order the server gives, the newest first', () => {
        const [older, newer] = ['First note', 'Second note'].map((note, i) =>
            entryRow({ id: `entry-${i}`, note }),
        );
        renderEntries([newer, older]);
        const [first, second] = [/Second note/, /First note/].map((note) =>
            screen.getByText(note),
        );
        expect(
            first.compareDocumentPosition(second) &
                Node.DOCUMENT_POSITION_FOLLOWING,
        ).toBeTruthy();
    });

    it('shows the note of a delivery', () => {
        show({ note: 'DR 1234' });
        expect(screen.getByText('DR 1234')).toBeTruthy();
    });

    it('f013 AS6-6 a count shows its difference now, and the one when counted', () => {
        const count = { type: 'count' as const, counted: 5, expected: 7 };
        show({ ...count, delta: -2 }, { variance: 1 });
        expect(
            screen.getByText('counted 5 of 4 expected · Was −2 when counted'),
        ).toBeTruthy();
        expect(screen.getByText('+1')).toBeTruthy();

        cleanup();
        show({ ...count, delta: -2 }, { variance: -2 });
        expect(screen.getByText('counted 5 of 7 expected')).toBeTruthy();
    });

    it('f013 AS6-6 a late entry shows when it was made and when it arrived', () => {
        show({}, { arrived_ms: 1_765_000_000_000 + 3_600_000 });
        expect(screen.getByText(/arrived/)).toBeTruthy();
    });

    it('shows the note of a count after its figures', () => {
        show({
            type: 'count',
            delta: -2,
            counted: 69,
            expected: 71,
            note: 'top shelf',
        });
        expect(
            screen.getByText('counted 69 of 71 expected · top shelf'),
        ).toBeTruthy();
    });

    it('f018 AS3-10 names the package that a unit was sold in', () => {
        show({ type: 'sold', delta: -1 }, { package: 'Full' });
        expect(screen.getByText('Sale, in Full')).toBeTruthy();

        cleanup();
        show({ type: 'sold', delta: -1 });
        expect(
            screen.getByText('Sale', { ignore: 'th, [data-column]' }),
        ).toBeTruthy();
    });

    it('f024 AS2-8: names the item that it was an add-on of', () => {
        show({ type: 'sold', delta: -1 }, { with: 'Deep Cleaning' });
        expect(screen.getByText('Sale, with Deep Cleaning')).toBeTruthy();
    });

    it('shows the reason of a write-off without a note', () => {
        show({ type: 'write_off', delta: -1, reason: 'damaged' });
        expect(screen.getByText('Damaged')).toBeTruthy();
    });
});

describe('the stock list', () => {
    const row = (name: string, retired: boolean): StockRow => ({
        item: {
            id: name,
            name,
            unit: 'sachet',
            icon: null,
            colour: null,
            low_stock: null,
            on_hand: 7,
            low: false,
            below_zero: false,
            last_count_ms: null,
        },
        retired,
        missing: 0,
        missing_value: zero,
        surplus: 0,
        surplus_value: zero,
    });

    it('marks a retired product that has units left and counts it apart', () => {
        render(
            <StockIndex
                shop={{ id: 'shop-1', time_zone: 'Asia/Manila' } as ShopSummary}
                filters={{ from: null, to: null }}
                fields={{}}
                rows={[row('Detergent', false), row('Starch', true)]}
                reasons={['damaged']}
            />,
        );

        expect(screen.getAllByText('Retired')).toHaveLength(1);
        expect(screen.getByText('Starch').closest('tr')?.textContent).toContain(
            'Retired',
        );
        expect(screen.getByText('1 product · 1 retired')).toBeTruthy();
    });

    const variant = (
        value: string,
        on_hand: number,
        more: Partial<StockRow['item']> = {},
        retired = false,
    ): StockRow => {
        const { item, ...of } = row(`Linen Spray, ${value}`, retired);
        const family = { id: 'spray', name: 'Linen Spray', options: ['Size'] };

        return {
            ...of,
            item: { ...item, on_hand, family, values: [value], ...more },
        };
    };
    const list = (...rows: StockRow[]) => {
        render(
            <StockIndex
                shop={{ id: 'shop-1', time_zone: 'Asia/Manila' } as ShopSummary}
                filters={{ from: null, to: null }}
                fields={{}}
                rows={rows}
                reasons={['damaged']}
            />,
        );

        return within(screen.getByRole('table', { name: 'Stock' }))
            .getAllByRole('row')
            .slice(1)
            .map((r) => {
                r.querySelectorAll('[data-column]').forEach((c) => c.remove());
                const cells = within(r).getAllByRole('cell');

                return [0, 1, 5].map((at) => cells[at].textContent).join(' | ');
            });
    };

    it('f025 AS3-1 has the variants under the name of their item, each with its units', () => {
        const rows = list(
            row('Bag', false),
            variant('100 ml', 8),
            variant('200 ml', 3),
        );
        expect(rows).toEqual([
            'Bag | 7 sachet | ',
            'Linen SpraySize |  | ',
            '100 ml | 8 sachet | ',
            '200 ml | 3 sachet | ',
        ]);
        expect(screen.getByLabelText('Linen Spray, 200 ml')).toBeTruthy();
        expect(screen.getByText('2 products')).toBeTruthy();
    });

    it('f025 AS3-3 says which variant is low', () => {
        const rows = list(
            variant('100 ml', 8),
            variant('200 ml', 3, { low: true }),
        );
        expect(rows.slice(1)).toEqual([
            '100 ml | 8 sachet | ',
            '200 ml | 3 sachet | Low',
        ]);
        expect(screen.getByText('1 product · 1 low')).toBeTruthy();
    });

    it('f025 AS3-4 keeps a retired variant that has units', () => {
        const rows = list(variant('100 ml', 8), variant('200 ml', 3, {}, true));
        expect(rows[2]).toBe('200 mlRetired | 3 sachet | ');
        expect(screen.getByText('1 product')).toBeTruthy();
    });
});
