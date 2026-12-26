import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import SaleList from '@/components/SaleList';
import { NotPaidOrders } from '@/components/ShiftOrders';
import type { Sale } from '@/types';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Link: ({ href, children }: { href: string; children: React.ReactNode }) => (
        <a href={href}>{children}</a>
    ),
    usePage: () => ({
        props: { role: 'owner', currentShop: { time_zone: 'Asia/Manila' } },
    }),
}));

afterEach(cleanup);

const NOW = Date.UTC(2026, 11, 25, 2);
const sale = (name: string | null) =>
    ({
        id: 'sale1',
        order: { id: 'o28', number: 28, name },
        ts_ms: NOW,
        arrived_ms: NOW,
        time_certain: true,
        recorded_by: 'ana',
        by_owner: false,
        place: null,
        device: null,
        payment: 'cash',
        method: null,
        photo: 'none',
        total: { minor: 6_000, text: '₱60.00' },
        lines: [],
        state: 'recorded',
        voids: [],
        can_request_void: false,
        owed: false,
        payments: [],
        photo_changes: [],
    }) as unknown as Sale;

describe('f018 AS4-8 the customer in the lists of sales', () => {
    const link = () => screen.getByRole('link').textContent;

    it('is beside the number, which is alone without a name', () => {
        render(<SaleList sales={[sale('Mira')]} tz="Asia/Manila" />);
        expect(link()).toBe('Order 28 · Mira');
        cleanup();

        render(<SaleList sales={[sale(null)]} tz="Asia/Manila" />);
        expect(link()).toBe('Order 28');
    });

    it('is in the orders of a shift that nobody paid', () => {
        render(
            <NotPaidOrders
                title="Not paid yet"
                sales={[sale('Mira')]}
                tz="Asia/Manila"
            />,
        );
        expect(link()).toBe('28 Mira');
    });
});
