import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { useState } from 'react';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import StockIndex from '@/pages/Stock/Index';
import StockShow from '@/pages/Stock/Show';
import type {
    Pack,
    ShopSummary,
    StockEntryRow,
    StockReport,
    StockRow,
} from '@/types';

// The stock pages as a whole with what is used, what is not sold and packs (027 US3, US5, US6).

const post = vi.hoisted(() => vi.fn());

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));
vi.mock('@/components/SalesTabs', () => ({ default: () => null }));
vi.mock('@inertiajs/react', () => ({
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    router: {},
    useForm: (start: object) => {
        const [data, setAll] = useState<Record<string, unknown>>({ ...start });
        let sent = (d: object): object => d;

        return {
            data,
            errors: {},
            processing: false,
            transform: (how: typeof sent) => (sent = how),
            setData: (to: string | Record<string, unknown>, value?: unknown) =>
                setAll(typeof to === 'string' ? { ...data, [to]: value } : to),
            reset: () => setAll({ ...start }),
            post: (_: string, options: { onSuccess: () => void }) => {
                post(sent(data));
                options.onSuccess();
            },
        };
    },
    usePage: () => ({
        props: { currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' } },
    }),
}));

beforeEach(() => post.mockReset());
afterEach(cleanup);

const SHOP = { id: 'shop-1', time_zone: 'Asia/Manila' } as ShopSummary;
const JUG: Pack = { name: 'jug', units: 4_000 };
const pesos = (minor: number) => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});

const row = (
    name: string,
    item: Partial<StockRow['item']> = {},
    more: Partial<StockRow> = {},
): StockRow => ({
    item: {
        id: name.toLowerCase(),
        name,
        unit: 'sachet',
        icon: null,
        colour: null,
        low_stock: null,
        on_hand: 7,
        low: false,
        below_zero: false,
        last_count_ms: null,
        ...item,
    },
    retired: false,
    missing: 0,
    missing_value: pesos(0),
    surplus: 0,
    surplus_value: pesos(0),
    ...more,
});
const ARIEL = row('Ariel');
const CLEANER = row(
    'Cleaner',
    { unit: 'ml', on_hand: 5_500, sold: 'not_sold', pack: JUG },
    { missing: 300, missing_value: null, surplus_value: null },
);

const list = (...rows: StockRow[]) => {
    render(
        <StockIndex
            shop={SHOP}
            filters={{ from: null, to: null }}
            fields={{}}
            rows={rows}
            reasons={['damaged']}
        />,
    );

    return (name: string) => {
        const cells = within(
            within(screen.getByRole('table', { name: 'Stock' }))
                .getByText(name)
                .closest('tr')!,
        ).getAllByRole('cell');
        cells.forEach((cell) =>
            cell.querySelectorAll('[data-column]').forEach((c) => c.remove()),
        );

        return cells.map((cell) => cell.textContent);
    };
};

const REPORT: StockReport = {
    opening: 1_240,
    closing: 5_500,
    by_type: { stock_in: 8_000, sold: 0, used: -3_440, count: -300 },
    missing: 300,
    missing_value: null,
    surplus: 0,
    surplus_value: null,
};
const entry = (
    id: string,
    of: Partial<StockEntryRow['entry']>,
    more: Partial<StockEntryRow> = {},
): StockEntryRow => ({
    entry: {
        id,
        item_id: 'cleaner',
        type: 'used',
        delta: -30,
        counted: null,
        expected: null,
        reason: null,
        note: null,
        reverses_id: null,
        sale_id: null,
        void_decision_id: null,
        ts_ms: 1_765_000_000_000,
        ...of,
    },
    arrived_ms: 1_765_000_000_000,
    time_certain: true,
    variance: null,
    recorded_by: null,
    device: null,
    package: null,
    with: null,
    reversed: false,
    reversible: false,
    ...more,
});
const WASH = { used_by_id: 'wash', used_by_name: 'Wash' };
const SHOES = { used_by_id: 'shoes', used_by_name: 'Shoe cleaning' };

const show = (report: Partial<StockReport> = {}, pack: Pack | null = JUG) =>
    render(
        <StockShow
            shop={SHOP}
            item={{
                id: 'cleaner',
                name: 'Cleaner',
                unit: 'ml',
                icon: null,
                colour: null,
                pack,
            }}
            filters={{ from: null, to: null }}
            fields={{}}
            report={{ ...REPORT, ...report }}
            used={[
                {
                    item_id: 'shoes',
                    name: SHOES.used_by_name,
                    units: 3_400,
                    put_back: 0,
                },
                { item_id: 'wash', name: 'Wash', units: 40, put_back: 3 },
            ]}
            entries={[
                entry('back', { type: 'voided_back', delta: 3, ...WASH }),
                entry(
                    'wash',
                    { delta: -40, sale_id: 'sale-1', ...WASH },
                    { sale_url: '/shifts/shift-1' },
                ),
                entry('shoes', { delta: -3_400, ...SHOES }),
                entry('in', { type: 'stock_in', delta: 8_000 }),
            ]}
        />,
    );
const tile = (label: string) =>
    screen.getByText(label, { selector: 'dt' }).parentElement!.textContent;
const entries = () =>
    within(screen.getByRole('table', { name: 'Entries' }))
        .getAllByRole('row')
        .slice(1)
        .map((r) => {
            r.querySelectorAll('[data-column]').forEach((c) => c.remove());
            const cells = within(r).getAllByRole('cell');

            return `${cells[0].textContent} | ${cells[2].textContent}`;
        });

describe('f027 the list of the stock', () => {
    it('f027 AS2-8 marks a product below zero', () => {
        const cells = list(
            row('Repellent', { on_hand: -30, unit: 'ml', below_zero: true }),
        )('Repellent');
        expect(cells[1]).toBe('−30 ml');
        expect(cells[5]).toBe('Below zero');
        expect(screen.getByText('1 product · 1 below zero')).toBeTruthy();
    });

    it('f027 AS5-5 has a difference of what is Not sold in units, without a value', () => {
        const cells = list(ARIEL, CLEANER);
        expect(cells('Cleaner').slice(3, 5)).toEqual(['300–', '0–']);
        expect(cells('Ariel').slice(3, 5)).toEqual(['0₱0.00', '0₱0.00']);
        expect(cells('Cleaner')[0]).toBe('CleanerNot sold');
        expect(cells('Ariel')[0]).toBe('Ariel');
    });

    it('f027 AS6-3 has the units and the packs they make', () => {
        const cells = list(ARIEL, CLEANER);
        expect(cells('Cleaner')[1]).toBe('5,500 ml1 jug and 1,500 ml');
        expect(cells('Ariel')[1]).toBe('7 sachet');
    });

    const type = (name: string, value: string) =>
        fireEvent.change(screen.getByRole('textbox', { name }), {
            target: { value },
        });
    const choose = (field: string, option: RegExp) => {
        fireEvent.click(screen.getByRole('combobox', { name: field }));
        fireEvent.click(screen.getByRole('option', { name: option }));
    };
    const record = () =>
        fireEvent.click(screen.getByRole('button', { name: 'Record' }));

    it('f027 AS6-2 records packs and units together', () => {
        list(CLEANER, ARIEL);
        type('Jugs', '2');
        type('ml', '1500');
        expect(screen.getByText('Together 9,500 ml')).toBeTruthy();
        record();
        expect(post).toHaveBeenCalledWith(
            expect.objectContaining({
                type: 'stock_in',
                entries: [{ item_id: 'cleaner', quantity: 9_500 }],
            }),
        );
    });

    it('f027 AS6-2 counts and writes off in packs too', () => {
        list(CLEANER);
        choose('Record', /Count/);
        expect(
            screen.getByRole('group', { name: 'Units on the shelf' }),
        ).toBeTruthy();
        type('Jugs', '1');
        type('ml', '1500');
        record();
        expect(post.mock.lastCall![0].entries).toEqual([
            { item_id: 'cleaner', counted: 5_500 },
        ]);

        choose('Record', /Write-off/);
        type('Jugs', '1');
        record();
        expect(post.mock.lastCall![0].entries).toEqual([
            {
                item_id: 'cleaner',
                quantity: 4_000,
                reason: 'damaged',
                note: null,
            },
        ]);
    });

    it('f027 AS6-2 starts empty for another product, and sends nothing typed as nothing', () => {
        list(CLEANER, ARIEL);
        type('Jugs', '2');
        choose('Product', /Ariel/);
        expect(screen.queryByRole('textbox', { name: 'Jugs' })).toBeNull();
        record();
        expect(post.mock.lastCall![0].entries).toEqual([
            { item_id: 'ariel', quantity: null },
        ]);
    });
});

describe('f027 the stock of one product', () => {
    it('f027 AS5-1 has the units used apart, after those sold', () => {
        show();
        expect(
            [...document.querySelectorAll('dt')].map((dt) => dt.textContent),
        ).toEqual([
            'Opening',
            'Stock in',
            'Sold',
            'Used',
            'Count corrections',
            'Missing',
            'Surplus',
            'Closing',
        ]);
        expect(tile('Used')).toBe('Used−3,440By service');
        expect(tile('Stock in')).toBe('Stock in+8,000');
    });

    it('f027 AS5-2 leads from what a service used to its entries, and back to all', () => {
        show();
        expect(entries()).toHaveLength(4);
        fireEvent.click(screen.getByRole('button', { name: 'By service' }));
        expect(
            within(screen.getByRole('list', { name: 'Used by service' }))
                .getAllByRole('listitem')
                .map((of) => of.textContent),
        ).toEqual([
            'Shoe cleaning3,400 mlEntries',
            'Wash40 ml, 3 put backEntries',
        ]);

        fireEvent.click(
            screen.getByRole('button', { name: 'Entries of Wash' }),
        );
        expect(entries()).toEqual([
            'Put back by voidsVoid, used by Wash | +3',
            'UsedBy Wash | −40',
        ]);
        expect(screen.getByText('Used by Wash. Newest first.')).toBeTruthy();
        expect(document.activeElement).toBe(
            screen.getByRole('region', { name: 'Entries' }),
        );

        fireEvent.click(screen.getByRole('button', { name: 'Show all' }));
        expect(entries()).toHaveLength(4);
        expect(screen.queryByRole('button', { name: 'Show all' })).toBeNull();
    });

    it('f027 AS5-3 has in each entry the item that used it', () => {
        show();
        expect(entries()[2]).toBe('UsedBy Shoe cleaning | −3,400');
        expect(entries()[3]).toBe('Stock in | +8,000');
    });

    it('f027 AS5-3 leads from an entry to its sale, where it has one', () => {
        show();
        const [link, ...others] = within(
            screen.getByRole('table', { name: 'Entries' }),
        ).getAllByRole('link');
        expect(others).toEqual([]);
        expect(link.textContent).toBe('Go to the sale');
        expect(link.getAttribute('href')).toBe('/shifts/shift-1');
        expect(link.closest('tr')!.textContent).toContain('By Wash');
    });

    it('f027 AS5-5 has a difference of what is Not sold without a value', () => {
        show();
        expect(tile('Missing')).toBe('Missing300–');
        expect(tile('Surplus')).toBe('Surplus0–');
    });

    it('f027 AS6-3 says what it comes in, and the packs at the end', () => {
        show();
        expect(screen.getByText('Comes in: jug of 4,000 ml')).toBeTruthy();
        expect(tile('Closing')).toBe('Closing5,5001 jug and 1,500 ml');

        cleanup();
        show({}, null);
        expect(screen.queryByText(/Comes in/)).toBeNull();
        expect(tile('Closing')).toBe('Closing5,500');
    });

    it('f027 AS2-8 is marked when it ends below zero', () => {
        show({ closing: -30 });
        expect(tile('Closing')).toBe('Closing−30Below zero');
    });
});
