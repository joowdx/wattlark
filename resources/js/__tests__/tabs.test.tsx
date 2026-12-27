import { cleanup, render, screen, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import SalesTabs from '@/components/SalesTabs';
import SetupTabs from '@/components/SetupTabs';
import { sectionHref } from '@/lib/nav';
import pictures from '@/lib/sales-pictures.json';
import { SALES } from '@/lib/sales';
import type { SharedProps } from '@/types';
import setupPictures from '../../pictures/setup.json';

// The tabs under a page's title (011 US4): their order, and what waits said in their names.

const state = vi.hoisted(() => ({ props: {} as Partial<SharedProps> }));

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({ props: state.props }),
    Link: ({
        children,
        ...rest
    }: {
        href: string;
        children: ReactNode;
        'aria-label'?: string;
        'aria-current'?: 'page';
    }) => <a {...rest}>{children}</a>,
}));

function owner(over: Partial<SharedProps> = {}): Partial<SharedProps> {
    return {
        role: 'owner',
        currentShop: {
            id: '1',
            name: 'Main St',
            time_zone: 'Asia/Manila',
            gap_threshold_s: 10,
        } as SharedProps['currentShop'],
        ...over,
    };
}

const names = (nav: string) =>
    within(screen.getByRole('navigation', { name: nav }))
        .getAllByRole('link')
        .map((a) => a.getAttribute('aria-label') ?? a.textContent);

afterEach(() => cleanup());

describe('the Sales tabs', () => {
    it('f011 AS4-3 Sales opens Shifts', () => {
        expect(sectionHref('sales', '1')).toBe('/shops/1/shifts');
    });

    it('f011 AS4-3 are in the order the owner uses them', () => {
        state.props = owner();
        render(<SalesTabs current="shifts" />);
        expect(names('Sales')).toEqual([
            'Shifts',
            'Payments',
            'Voids',
            'Items',
            'Stock',
            'Machines',
            'Counter',
        ]);
        expect(
            screen
                .getByRole('link', { name: 'Shifts' })
                .getAttribute('aria-current'),
        ).toBe('page');
        expect(
            screen
                .getByRole('link', { name: 'Voids' })
                .getAttribute('aria-current'),
        ).toBeNull();
    });

    it.each([
        [4, 'Payments, 4 need a look'],
        [1, 'Payments, 1 needs a look'],
        [0, 'Payments'],
    ])(
        'f026 AS6-9 say how many payments need a look: %s',
        (paymentsToCheck, name) => {
            state.props = owner({ paymentsToCheck });
            render(<SalesTabs current="voids" />);
            expect(names('Sales')[1]).toBe(name);
        },
    );

    it('f011 AS4-3 say how many wait, with held records after Voids', () => {
        state.props = owner({
            pendingVoids: 2,
            stockAlerts: 1,
            heldRecords: { waiting: 3, ever: true },
        });
        render(<SalesTabs current="stock" />);
        expect(names('Sales')).toEqual([
            'Shifts',
            'Payments',
            'Voids, 2 waiting',
            'Held, 3 waiting',
            'Items',
            'Stock, 1 low or below zero',
            'Machines',
            'Counter',
        ]);
        expect(
            screen.getByRole('link', { name: 'Voids, 2 waiting' }).textContent,
        ).toBe('Voids2');
    });
});

describe('the pages of Sales', () => {
    it('f019 FR-033 no two have the same colour', () => {
        const { shift, ...pages } = pictures;
        const all = { ...pages, machines: setupPictures.machines };
        const washes = Object.values(SALES).map(({ tint }) => tint);

        expect(Object.keys(all).sort()).toEqual(Object.keys(SALES).sort());
        expect(new Set(washes).size).toBe(washes.length);
        expect(new Set(Object.values(all).map(({ light }) => light)).size).toBe(
            washes.length,
        );
        expect(shift.light).toBe(pictures.shifts.light);
    });
});

describe('the Setup tabs', () => {
    it('f011 AS4-3 keep their order', () => {
        render(<SetupTabs shopId="1" current="items" />);
        expect(names('Setup')).toEqual([
            'Machines',
            'Meters',
            'Prices',
            'Queues',
            'Payments',
            'Attendants',
            'Devices',
            'Shop',
        ]);
        expect(
            screen
                .getByRole('link', { name: 'Prices' })
                .getAttribute('aria-current'),
        ).toBe('page');
    });
});
