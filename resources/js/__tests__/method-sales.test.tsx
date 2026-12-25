import { cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import MethodSales from '@/pages/PaymentMethods/Sales';
import type { MethodSale, Money } from '@/types';

// The sales behind a method's total (015 US4).

vi.mock('@inertiajs/react', () => ({
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
    usePage: () => ({
        props: {
            role: 'owner',
            currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' },
        },
    }),
}));

afterEach(cleanup);

const peso = (minor: number): Money => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});

const made = Date.UTC(2026, 11, 2, 1, 30);

const sale: MethodSale = {
    id: 'sale-1',
    order: null,
    name: null,
    ts_ms: made,
    arrived_ms: made,
    time_certain: true,
    recorded_by: 'ana',
    by_owner: false,
    place: { shift_id: 'shift-2', attendant: 'ana' },
    device: 'Counter phone',
    payment: 'method',
    method: { id: 'm-bpi', name: 'BPI' },
    reference: 'BPI0001',
    ref_source: 'typed',
    ref_read: null,
    photo: 'none',
    receipt_amount: null,
    old_details: false,
    deleted_method: false,
    total: peso(3_000),
    lines: [],
    state: 'recorded',
    voids: [],
    can_request_void: true,
    owed: false,
    payments: [],
    photo_changes: [],
    taken: null,
    account: { bank: 'BPI', end: '4821' },
};

const page = {
    method: { id: 'm-bpi', name: 'BPI' },
    filters: {
        shift: null,
        day: null,
        owner: null,
        from: null,
        to: null,
        attendant: null,
    },
    attendant: null,
    total: peso(4_500),
    at_closing: null,
    sales: [
        sale,
        {
            ...sale,
            id: 'sale-2',
            total: peso(1_500),
            recorded_by: 'jude',
            by_owner: true,
            device: null,
            reference: null,
            ref_source: null,
            account: { number: '0917 555 0123' },
        },
    ],
};

/** What each cell says, without the column's name that a phone shows in it. */
const cells = () =>
    screen.getAllByRole('row').map((row) =>
        [...row.querySelectorAll('th, td')].map((cell) =>
            [...cell.childNodes]
                .filter((n) => !(n as Element).matches?.('[data-column]'))
                .map((n) => n.textContent)
                .join(''),
        ),
    );

describe('PaymentMethods/Sales', () => {
    it('f015 AS4-5 lists time, reference, attendant, account and amount', () => {
        render(<MethodSales {...page} />);

        expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
            'BPI sales',
        );
        const [head, first, second] = cells();
        expect(head).toEqual([
            'Time',
            'Reference',
            'Taken by',
            'Account',
            'Amount',
        ]);
        expect(first[0]).toContain('9:30');
        expect(first.slice(1)).toEqual([
            'BPI0001Typed',
            'ana · Counter phone',
            'BPI, ends in 4821',
            '₱30.00',
        ]);
        expect(second.slice(1)).toEqual([
            '',
            'judeOwner',
            '0917 555 0123',
            '₱15.00',
        ]);
        expect(screen.getByText('Total of 2 sales')).toBeTruthy();
        expect(screen.getByText('₱45.00')).toBeTruthy();
    });

    it('f015 AS4-5 says which sales they are', () => {
        const description = (filters: object, attendant: string | null) => {
            cleanup();
            render(
                <MethodSales
                    {...page}
                    filters={{ ...page.filters, ...filters }}
                    attendant={attendant}
                />,
            );

            return screen.getByRole('banner').textContent;
        };

        expect(description({ shift: 'shift-2' }, 'ana')).toContain(
            "In ana's shift",
        );
        expect(screen.getByText('Voided sales are left out.')).toBeTruthy();
        expect(description({ day: '2026-12-01' }, null)).toContain(
            '2026-12-01, without voids.',
        );
        expect(description({}, null)).toContain(
            'In all shifts and without one',
        );
        expect(
            description({ from: '2026-12-01', to: '2026-12-03' }, null),
        ).toContain('2026-12-01 to 2026-12-03, without voids.');
        expect(
            description({ from: '2026-12-01', attendant: 'u-ana' }, 'ana'),
        ).toContain('From 2026-12-01, without voids.');
        expect(description({ to: '2026-12-03' }, null)).toContain(
            'Until 2026-12-03, without voids.',
        );
    });

    it('f015 shows what the closing had when the total changed since', () => {
        render(<MethodSales {...page} at_closing={peso(3_000)} />);
        expect(screen.getByText(/₱30.00 at closing/)).toBeTruthy();

        cleanup();
        render(<MethodSales {...page} at_closing={peso(4_500)} />);
        expect(screen.queryByText(/at closing/)).toBeNull();
    });

    it('f015 says when there are none', () => {
        render(<MethodSales {...page} sales={[]} total={peso(0)} />);
        expect(screen.getByText('No BPI sales here.')).toBeTruthy();
    });
});
