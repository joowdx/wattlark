import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ItemSales from '@/pages/ItemSales';

// Packages in Items (018 US5): opened to what was in them, or broken down into their items.

const state = vi.hoisted(() => ({
    visits: [] as { url: string; data: Record<string, string> }[],
}));

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@inertiajs/react', () => ({
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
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

type Props = ComponentProps<typeof ItemSales>;
type Row = Props['rows'][number];

const peso = (minor: number) => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});
const row = (
    name: string,
    kind: Row['kind'],
    quantity: number,
    minor: number,
    items?: Row[],
): Row => ({
    item_id: name.toLowerCase(),
    name,
    kind,
    icon: null,
    colour: null,
    quantity,
    as_add_on: 0,
    amount: peso(minor),
    unpaid: peso(0),
    items,
});

const SOLD = [
    row('Full', 'package', 2, 36_000, [
        row('Wash', 'washer', 2, 16_000),
        row('Ariel', 'product', 1, 5_000),
        row('Surf', 'product', 1, 15_000),
    ]),
    row('Wash', 'washer', 1, 6_000),
];
const ITEMS = [
    row('Wash', 'washer', 3, 22_000),
    row('Ariel', 'product', 1, 5_000),
    row('Surf', 'product', 1, 15_000),
];
const DAYS = { from: '2026-12-01', to: '2026-12-02' };

const show = (more: Partial<Props> = {}) =>
    render(
        <ItemSales
            filters={DAYS}
            view="sold"
            fields={{}}
            rows={SOLD}
            total={peso(42_000)}
            unpaid={peso(0)}
            {...more}
        />,
    );
const byItem = (more: Partial<Props> = {}) =>
    show({ view: 'items', rows: ITEMS, ...more });

/** The name, how many and how much of each row, the totals last. */
const rows = () =>
    within(screen.getByRole('table'))
        .getAllByRole('row')
        .slice(1)
        .map((r) => {
            const [item, sold, amount] = within(r)
                .getAllByRole('cell')
                .map((c) => {
                    c.querySelector('[data-column]')?.remove();

                    return c.textContent;
                });

            return `${item} | ${sold} | ${amount}`;
        });
const inFull = () => screen.getByRole('button', { name: 'What was in Full' });

describe('packages in Items', () => {
    it('f018 AS5-2 a package opens to each item with how many and its share', () => {
        show();
        expect(rows()).toEqual([
            'FullPackage | 2 | ₱360.00',
            'WashWashing | 1 | ₱60.00',
            'Total |  | ₱420.00',
        ]);
        expect(inFull().getAttribute('aria-expanded')).toBe('false');
        expect(screen.queryByText(/worked out/)).toBeNull();

        fireEvent.click(inFull());
        expect(inFull().getAttribute('aria-expanded')).toBe('true');
        expect(rows()).toEqual([
            'FullPackage | 2 | ₱360.00',
            'Wash | 2 | ₱160.00',
            'Ariel | 1 | ₱50.00',
            'Surf | 1 | ₱150.00',
            'WashWashing | 1 | ₱60.00',
            'Total |  | ₱420.00',
        ]);
        expect(
            screen.getByText(
                'The amounts inside a package are its price shared over its items, worked out from the prices then, not charged.',
            ),
        ).toBeTruthy();
        // What is opened is no other item that was sold.
        expect(screen.getByText(/2 items · ₱420.00/)).toBeTruthy();

        fireEvent.click(inFull());
        expect(rows()).toHaveLength(3);
    });

    it('f018 AS5-2 only a package has a button to open', () => {
        show({ rows: [SOLD[1]] });
        expect(
            screen.queryByRole('button', { name: /^What was in/ }),
        ).toBeNull();
    });

    const SPRAY = {
        ...row('Linen Spray', 'product', 10, 144_000),
        variants: [
            row('100 ml', 'product', 3, 36_000),
            row('200 ml', 'product', 4, 80_000),
            { ...row('Without a variant', 'product', 3, 28_000) },
        ].map((v) => ({ ...v, item_id: v.item_id.replace(/^without.*/, '') })),
    };
    const spray = () =>
        screen.getByRole('button', { name: 'Variants of Linen Spray' });

    it('f025 AS6-3 f025 AS6-4 an item opens to its variants, and to what was sold without one', () => {
        for (const view of ['sold', 'items'] as const) {
            show({ view, rows: [SPRAY], total: peso(144_000) });
            expect(rows()).toEqual([
                'Linen SprayProduct | 10 | ₱1440.00',
                'Total |  | ₱1440.00',
            ]);
            expect(spray().getAttribute('aria-expanded')).toBe('false');
            fireEvent.click(spray());
            expect(spray().getAttribute('aria-expanded')).toBe('true');
            expect(rows()).toEqual([
                'Linen SprayProduct | 10 | ₱1440.00',
                '100 ml | 3 | ₱360.00',
                '200 ml | 4 | ₱800.00',
                'Without a variant | 3 | ₱280.00',
                'Total |  | ₱1440.00',
            ]);
            cleanup();
        }
    });

    it('f025 AS6-3 the money of a variant is no share', () => {
        show({ rows: [SPRAY], total: peso(144_000) });
        fireEvent.click(spray());
        expect(screen.queryByText(/worked out/)).toBeNull();
    });

    it('f018 AS5-3 By item has no packages and says that their money is shared', () => {
        byItem();
        expect(rows()).toEqual([
            'WashWashing | 3 | ₱220.00',
            'ArielProduct | 1 | ₱50.00',
            'SurfProduct | 1 | ₱150.00',
            'Total |  | ₱420.00',
        ]);
        expect(
            screen.getByText(
                'The money of packages is shared over their items, worked out from the prices then, not charged.',
            ),
        ).toBeTruthy();
    });

    it('f018 AS5-3 the toggle keeps the days', () => {
        show();
        const chosen = () =>
            screen
                .getAllByRole('radio')
                .filter((r) => r.getAttribute('aria-checked') === 'true')
                .map((r) => r.textContent);
        expect(screen.getAllByRole('radio').map((r) => r.textContent)).toEqual([
            'As sold',
            'By item',
        ]);
        expect(chosen()).toEqual(['As sold']);
        fireEvent.click(screen.getByRole('radio', { name: 'By item' }));
        cleanup();

        byItem();
        expect(chosen()).toEqual(['By item']);
        fireEvent.click(screen.getByRole('radio', { name: 'As sold' }));
        const url = '/shops/shop-1/items';
        expect(state.visits).toEqual([
            { url, data: { ...DAYS, view: 'items' } },
            { url, data: DAYS },
        ]);
    });

    it('f018 AS5-3 Show and Clear keep the view', () => {
        byItem({ filters: { from: '2026-12-01', to: null } });
        fireEvent.submit(
            screen.getByRole('button', { name: 'Show' }).closest('form')!,
        );
        expect(state.visits.map((v) => v.data)).toEqual([
            { from: '2026-12-01', view: 'items' },
        ]);
        const clear = () =>
            screen.getByRole('link', { name: 'Clear' }).getAttribute('href');
        expect(clear()).toBe('/shops/shop-1/items?view=items');
        cleanup();

        show();
        expect(clear()).toBe('/shops/shop-1/items');
    });

    it('f018 AS5-3 the toggle stays when nothing was sold', () => {
        byItem({ rows: [], total: peso(0) });
        expect(screen.getByText('Nothing sold on these days.')).toBeTruthy();
        expect(screen.getAllByRole('radio')).toHaveLength(2);
        expect(screen.queryByText(/worked out/)).toBeNull();
    });
});
