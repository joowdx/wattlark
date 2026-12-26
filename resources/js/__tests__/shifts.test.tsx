import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import SaleList from '@/components/SaleList';
import ShiftSummaryCard from '@/components/ShiftSummary';
import ItemSales from '@/pages/ItemSales';
import { EarlierOrders, NotPaidOrders } from '@/components/ShiftOrders';
import NoShiftSales from '@/pages/Shifts/NoShift';
import ShiftsIndex from '@/pages/Shifts/Index';
import type {
    EarlierPayment,
    MethodTotal,
    Money,
    NoShiftRow,
    Sale,
    ShiftSummary,
} from '@/types';
import { taken } from './takenPayments';

// The owner's shift list and item totals (003 T079): the totals row, the open shift's flags, and
// filters that go into the address with the empty ones left out.

const state = vi.hoisted(() => ({
    visits: [] as { url: string; data: Record<string, string> }[],
}));

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@inertiajs/react', () => ({
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
    useForm: () => ({}),
    useRemember: (initial: object) => [initial, vi.fn()],
    router: {
        get: (url: string, data: Record<string, string>) =>
            state.visits.push({ url, data }),
    },
    usePage: () => ({
        props: {
            role: 'owner',
            currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' },
        },
    }),
}));

afterEach(() => {
    cleanup();
    state.visits = [];
});

const peso = (minor: number): Money => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});

const gcash = (minor: number): MethodTotal => ({
    id: 'm-gcash',
    name: 'GCash',
    total: peso(minor),
});

const open: ShiftSummary = {
    id: 'shift-2',
    attendant: 'ben',
    opened_ms: Date.UTC(2026, 11, 2, 1),
    opened_arrived_ms: Date.UTC(2026, 11, 2, 1),
    opened_certain: true,
    closed_ms: null,
    closed_arrived_ms: null,
    closed_certain: null,
    closed_by: null,
    opened_device: null,
    closed_device: null,
    age_ms: 3 * 3_600_000,
    float: peso(50_000),
    cash: peso(6_000),
    cash_at_closing: null,
    owner_cash: peso(1_500),
    methods: [],
    methods_at_closing: null,
    voided: peso(5_000),
    pending_count: 0,
    expected: peso(56_000),
    counted: null,
    difference: null,
    adjustment: null,
    after_closing: { count: 0, cash: peso(0), methods: [] },
    overlaps: [],
    offline: [],
    clock_flag: true,
};

describe('Shifts/Index', () => {
    it('lists each shift with its flags and a totals row', () => {
        render(
            <ShiftsIndex
                filters={{ attendant: null, from: null, to: null }}
                fields={{}}
                attendants={[{ id: 'u-ben', username: 'ben' }]}
                shifts={[open]}
                no_shift={[]}
                totals={{
                    float: peso(50_000),
                    cash: peso(6_000),
                    methods: [],
                    voided: peso(5_000),
                    expected: peso(56_000),
                    counted: null,
                    difference: null,
                }}
            />,
        );

        expect(screen.getByText(/Open 3 h 0 min/)).toBeTruthy();
        expect(screen.getByText('Clock changed during shift')).toBeTruthy();
        expect(screen.getByText('Total of 1 shift')).toBeTruthy();
        expect(screen.getAllByText('₱560.00')).toHaveLength(2);
    });

    it('f013 AS6-2 says in the row what was made after closing, since the total has it', () => {
        render(
            <ShiftsIndex
                filters={{ attendant: null, from: null, to: null }}
                fields={{}}
                attendants={[]}
                shifts={[
                    {
                        ...open,
                        after_closing: {
                            count: 2,
                            cash: peso(2_000),
                            methods: [gcash(1_500)],
                        },
                    },
                ]}
                no_shift={[]}
                totals={{
                    float: peso(50_000),
                    cash: peso(8_000),
                    methods: [gcash(1_500)],
                    voided: peso(5_000),
                    expected: peso(56_000),
                    counted: null,
                    difference: null,
                }}
            />,
        );

        expect(
            screen.getByText(
                'Made after closing, in the total only: ₱20.00 cash, ₱15.00 GCash',
            ),
        ).toBeTruthy();
    });

    it('f011 AS2-6 puts the owner’s no-shift sales among the shifts, by their last sale', () => {
        const noShift = (date: string, last_ms: number): NoShiftRow => ({
            date,
            owner_id: 'u-jude',
            owner: 'jude',
            sales: 3,
            cash: peso(9_500),
            methods: [gcash(2_000)],
            voided: peso(4_000),
            last_ms,
        });
        render(
            <ShiftsIndex
                filters={{ attendant: null, from: null, to: null }}
                fields={{}}
                attendants={[]}
                shifts={[open]}
                no_shift={[
                    noShift('2026-12-03', open.opened_ms + 86_400_000),
                    noShift('2026-12-01', open.opened_ms - 86_400_000),
                ]}
                totals={{
                    float: peso(50_000),
                    cash: peso(25_000),
                    methods: [gcash(4_000)],
                    voided: peso(13_000),
                    expected: peso(56_000),
                    counted: null,
                    difference: null,
                }}
            />,
        );

        const rows = screen.getAllByRole('row').slice(1);
        expect(
            rows.map((r) => r.querySelector('a')?.getAttribute('href')),
        ).toEqual([
            '/shops/shop-1/counter/2026-12-03?owner=u-jude',
            '/shifts/shift-2',
            '/shops/shop-1/counter/2026-12-01?owner=u-jude',
            '/shops/shop-1/payments/taken?method=cash&of=shifts',
        ]);
        const cells = [...rows[0].querySelectorAll('td')].map(
            (c) => (c.lastChild as ChildNode).textContent,
        );
        expect(cells[0]).toContain('No shift');
        expect(cells[0]).toContain('3 sales');
        expect(cells.slice(1)).toEqual([
            '₱95.00',
            '₱20.00',
            '₱40.00',
            '—',
            '—',
            '—',
        ]);
        expect(rows[3].textContent).toContain(
            'Total of 1 shift and sales with no shift',
        );
    });

    it('f015 AS4-5, f026 AS1-6 opens the payments behind a figure', () => {
        const noShift: NoShiftRow = {
            date: '2026-12-01',
            owner_id: 'u-jude',
            owner: 'jude',
            sales: 1,
            cash: peso(0),
            methods: [gcash(1_500)],
            voided: peso(0),
            last_ms: open.opened_ms - 86_400_000,
        };
        render(
            <ShiftsIndex
                filters={{ attendant: null, from: '2026-12-01', to: null }}
                fields={{}}
                attendants={[]}
                shifts={[{ ...open, methods: [gcash(2_000)] }]}
                no_shift={[noShift]}
                totals={{
                    float: peso(50_000),
                    cash: peso(6_100),
                    methods: [gcash(3_500)],
                    voided: peso(5_000),
                    expected: peso(56_000),
                    counted: null,
                    difference: null,
                }}
            />,
        );

        const opens = (figure: string) =>
            screen.getByRole('link', { name: figure }).getAttribute('href');
        const page = '/shops/shop-1/payments/taken';
        const gcashs = `${page}?method=m-gcash`;
        const cash = `${page}?method=cash`;
        expect(opens('₱20.00')).toBe(`${gcashs}&shift=shift-2`);
        expect(opens('₱15.00')).toBe(`${gcashs}&day=2026-12-01&owner=u-jude`);
        expect(opens('₱35.00')).toBe(`${gcashs}&of=shifts&from=2026-12-01`);
        expect(opens('₱60.00')).toBe(`${cash}&shift=shift-2`);
        expect(opens('₱0.00')).toBe(`${cash}&day=2026-12-01&owner=u-jude`);
        expect(opens('₱61.00')).toBe(`${cash}&of=shifts&from=2026-12-01`);
    });

    it('f015 has one column for each method used, and a dash where a shift has none', () => {
        const maya = { id: 'm-maya', name: 'Maya', total: peso(3_000) };
        render(
            <ShiftsIndex
                filters={{ attendant: null, from: null, to: null }}
                fields={{}}
                attendants={[]}
                shifts={[
                    { ...open, methods: [gcash(2_000)] },
                    { ...open, id: 'shift-1', methods: [maya] },
                ]}
                no_shift={[]}
                totals={{
                    float: peso(100_000),
                    cash: peso(12_000),
                    methods: [gcash(2_000), maya],
                    voided: peso(10_000),
                    expected: peso(112_000),
                    counted: null,
                    difference: null,
                }}
            />,
        );

        const cells = screen
            .getAllByRole('row')
            .map((row) =>
                [...row.querySelectorAll('th, td')]
                    .slice(1, 5)
                    .map((c) => c.textContent),
            );
        // On a phone each amount has its column's name before it.
        const amounts = (...texts: string[]) =>
            ['Cash', 'GCash', 'Maya', 'Voided'].map(
                (name, i) => name + texts[i],
            );
        expect(cells).toEqual([
            ['Cash', 'GCash', 'Maya', 'Voided'],
            amounts('₱60.00', '₱20.00', '—', '₱50.00'),
            amounts('₱60.00', '—', '₱30.00', '₱50.00'),
            amounts('₱120.00', '₱20.00', '₱30.00', '₱100.00'),
        ]);
    });

    it('sends the set filters only and shows a refused date beside its field', () => {
        render(
            <ShiftsIndex
                filters={{
                    attendant: null,
                    from: '2026-12-02',
                    to: '2026-12-01',
                }}
                fields={{
                    to: 'The end date must be on or after the start date.',
                }}
                attendants={[]}
                shifts={[]}
                no_shift={[]}
                totals={{
                    float: peso(0),
                    cash: peso(0),
                    methods: [],
                    voided: peso(0),
                    expected: peso(0),
                    counted: null,
                    difference: null,
                }}
            />,
        );

        expect(
            screen.getByText(
                'The end date must be on or after the start date.',
            ),
        ).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Show' }));
        expect(state.visits).toEqual([
            {
                url: '/shops/shop-1/shifts',
                data: { from: '2026-12-02', to: '2026-12-01' },
            },
        ]);
    });
});

describe('Shifts/NoShift', () => {
    it('f011 AS2-6 shows the day’s sales and what they took', () => {
        render(
            <NoShiftSales
                date="2026-12-03"
                owner_id="u-jude"
                sold_by="jude"
                sales={[]}
                earlier={[]}
                cash={peso(9_500)}
                methods={[gcash(2_000)]}
                voided={peso(4_000)}
            />,
        );

        expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
            'Sales with no shift',
        );
        expect(screen.getByText(/2026-12-03, sold by jude/)).toBeTruthy();
        expect(screen.getByText('₱95.00')).toBeTruthy();
        expect(
            screen.getByRole('link', { name: '₱20.00' }).getAttribute('href'),
        ).toBe(
            '/shops/shop-1/payments/taken?method=m-gcash&day=2026-12-03&owner=u-jude',
        );
        expect(screen.getByText('₱40.00')).toBeTruthy();
    });
});

describe('ItemSales', () => {
    it('shows each item with its kind and the total', () => {
        render(
            <ItemSales
                filters={{ from: '2026-12-01', to: '2026-12-02' }}
                view="sold"
                fields={{}}
                rows={[
                    {
                        item_id: 'i-wash',
                        name: 'Wash',
                        kind: 'washer',
                        icon: null,
                        colour: null,
                        quantity: 3,
                        as_add_on: 0,
                        amount: peso(18_000),
                        unpaid: peso(0),
                    },
                ]}
                total={peso(18_000)}
                unpaid={peso(0)}
            />,
        );

        expect(screen.getByText('Wash')).toBeTruthy();
        expect(screen.getByText('Washing')).toBeTruthy();
        expect(screen.getByText('3')).toBeTruthy();
        expect(screen.getAllByText('₱180.00')).toHaveLength(2);
    });
});

describe('Orders paid later', () => {
    it('f014 FR-034 shows how much of an item is not paid yet, only when some is', () => {
        const row = (unpaid: number) => ({
            item_id: 'i-wash',
            name: 'Wash',
            kind: 'washer' as const,
            icon: null,
            colour: null,
            quantity: 3,
            as_add_on: 0,
            amount: peso(18_000),
            unpaid: peso(unpaid),
        });
        const show = (unpaid: number) =>
            render(
                <ItemSales
                    filters={{ from: '2026-12-01', to: '2026-12-02' }}
                    view="sold"
                    fields={{}}
                    rows={[row(unpaid)]}
                    total={peso(18_000)}
                    unpaid={peso(unpaid)}
                />,
            );
        show(6_000);
        expect(
            screen.getByRole('columnheader', { name: 'Not paid yet' }),
        ).toBeTruthy();
        expect(screen.getAllByText('₱60.00')).toHaveLength(2);
        cleanup();

        show(0);
        expect(screen.queryByText('Not paid yet')).toBeNull();
    });

    it('f014 AS8-7 a shift lists what was not paid when it closed, and what it took for earlier orders', () => {
        const sold = {
            id: 's1',
            order: { id: 'o27', number: 27, name: null },
            name: null,
            ts_ms: open.opened_ms,
            total: peso(14_000),
        } as Sale;
        const paid: EarlierPayment = {
            order: { id: 'o12', number: 12 },
            name: 'Ana',
            sold_ms: open.opened_ms - 86_400_000,
            payment: taken({
                ts_ms: open.opened_ms,
                by: 'ben',
                taken_by_other: true,
                amount: peso(9_000),
                reference: '1234567890123',
            }),
        };
        render(
            <>
                <NotPaidOrders
                    title="Not paid when it closed"
                    sales={[sold]}
                    tz="Asia/Manila"
                />
                <EarlierOrders payments={[paid]} tz="Asia/Manila" />
            </>,
        );

        const list = (name: string) => screen.getByRole('table', { name });
        const unpaid = list('Not paid when it closed');
        expect(unpaid.textContent).toContain('₱140.00');
        expect(unpaid.querySelector('a')?.getAttribute('href')).toBe(
            '/orders/o27',
        );
        const earlier = list('Paid for earlier orders');
        expect(earlier.textContent).toContain('ben');
        expect(earlier.textContent).toMatch(/GCash.*1234567890123/);
        expect(earlier.textContent).toContain('₱90.00');
        expect(earlier.querySelector('a')?.getAttribute('href')).toBe(
            '/orders/o12',
        );
    });

    it('shows neither list when there is nothing on it', () => {
        const { container } = render(
            <>
                <NotPaidOrders
                    title="Not paid yet"
                    sales={[]}
                    tz="Asia/Manila"
                />
                <EarlierOrders payments={[]} tz="Asia/Manila" />
            </>,
        );
        expect(container.textContent).toBe('');
    });
});

describe('A shift with owner sales', () => {
    it('f011 AS1-6 marks the owner’s sales and names their part of the cash', () => {
        const sale = (id: string, recorded_by: string): Sale => ({
            order: null,
            name: null,
            id,
            ts_ms: open.opened_ms,
            arrived_ms: open.opened_ms,
            time_certain: true,
            recorded_by,
            by_owner: recorded_by === 'jude',
            place: { shift_id: open.id, attendant: 'ben' },
            device: 'Counter phone',
            total: peso(1_500),
            lines: [],
            state: 'recorded',
            voids: [],
            can_request_void: false,
            owed: false,
            payments: [],
            photo_changes: [],
        });
        render(
            <>
                <ShiftSummaryCard shift={open} tz="Asia/Manila" />
                <SaleList
                    sales={[sale('s1', 'jude'), sale('s2', 'ben')]}
                    tz="Asia/Manila"
                />
            </>,
        );

        expect(screen.getAllByText('Owner')).toHaveLength(1);
        expect(
            screen.getByText('₱15.00 of it sold by the owner.'),
        ).toBeTruthy();
    });
});
