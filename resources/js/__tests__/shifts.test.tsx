import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ItemSales from '@/pages/ItemSales';
import ShiftsIndex from '@/pages/Shifts/Index';
import type { Money, ShiftSummary } from '@/types';

// The owner's shift list and item totals (003 T079): the totals row, the open shift's flags, and
// filters that go into the address with the empty ones left out.

const state = vi.hoisted(() => ({
    visits: [] as { url: string; data: Record<string, string> }[],
}));

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@inertiajs/react', () => ({
    Link: ({ children }: { children: ReactNode }) => <a>{children}</a>,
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

const open: ShiftSummary = {
    id: 'shift-2',
    attendant: 'ben',
    opened_ms: Date.UTC(2026, 11, 2, 1),
    closed_ms: null,
    closed_by: null,
    opened_device: null,
    closed_device: null,
    age_ms: 3 * 3_600_000,
    float: peso(50_000),
    cash: peso(6_000),
    gcash: peso(0),
    voided: peso(5_000),
    pending_count: 0,
    expected: peso(56_000),
    counted: null,
    difference: null,
    adjustment: null,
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
                totals={{
                    float: peso(50_000),
                    cash: peso(6_000),
                    gcash: peso(0),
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
                totals={{
                    float: peso(0),
                    cash: peso(0),
                    gcash: peso(0),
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

describe('ItemSales', () => {
    it('shows each item with its kind and the total', () => {
        render(
            <ItemSales
                filters={{ from: '2026-12-01', to: '2026-12-02' }}
                fields={{}}
                rows={[
                    {
                        item_id: 'i-wash',
                        name: 'Wash',
                        kind: 'washer',
                        quantity: 3,
                        amount: peso(18_000),
                    },
                ]}
                total={peso(18_000)}
            />,
        );

        expect(screen.getByText('Wash')).toBeTruthy();
        expect(screen.getByText('Washer service')).toBeTruthy();
        expect(screen.getByText('3')).toBeTruthy();
        expect(screen.getAllByText('₱180.00')).toHaveLength(2);
    });
});
