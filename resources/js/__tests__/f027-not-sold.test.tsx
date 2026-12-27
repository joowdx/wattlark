import {
    act,
    cleanup,
    fireEvent,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { CatalogueItem } from '@/types';
import { inShop, server, wideWindow } from './setupPages';
import {
    fakeLayout,
    group,
    LIST,
    narrowWindow,
    says,
    showForm,
    showPrices,
    signs,
    sold,
} from './soldForm';
import {
    FAMILIES,
    send,
    SPRAY,
    table,
    type,
    variant,
    VARIED,
} from './variantForm';

// A product that only the shop uses: its form and Prices (027 US3).

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    server.sent = {};
    inShop();
    fakeLayout();
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const pick = (name: string) =>
    fireEvent.click(within(group('Sold')!).getByRole('radio', { name }));
const priceField = () => screen.queryByRole('textbox', { name: 'Price' });
const sign = (name: string) => screen.queryByRole('switch', { name });

const usedBy = (...names: string[]) => ({
    used_by: names.map((name) => ({
        item_id: name,
        name,
        amount: 1,
        family: null,
    })),
});
const CLEANER = sold('cleaner', 'Shoe Cleaner', 'product', 0, {
    sold: 'not_sold',
    price: null,
    unit: 'ml',
    on_hand: 5_500,
    ...usedBy('Deep Cleaning', 'Premium Cleaning'),
});
const notSold = (item: CatalogueItem): CatalogueItem =>
    item.family === 'spray'
        ? { ...item, sold: 'not_sold', price: null, offered_by: [] }
        : item;

describe('f027 AS3-1 a product that is not sold', () => {
    it('f027 AS3-1 has no price and is counted by its unit', () => {
        showForm(['product']);
        expect(priceField()).toBeTruthy();
        expect(screen.getByLabelText('Sold by the')).toBeTruthy();

        pick('Not sold');
        expect(says(group('Sold')!)).toBe(
            'Only for the shop. It has a stock and no price.',
        );
        expect(priceField()).toBeNull();
        expect(sign('One only')).toBeNull();
        expect(screen.getByLabelText('Counted by the')).toBeTruthy();
        expect(screen.getByLabelText('Low at')).toBeTruthy();

        const sent = send('Add the item');
        expect(sent).toMatchObject({ sold: 'not_sold' });
        expect(sent).not.toHaveProperty('price');
        expect(sent).not.toHaveProperty('one_only');
    });

    it('f027 AS3-1 is only for a product', () => {
        showForm(['service']);
        expect(
            within(group('Sold')!).queryByRole('radio', { name: 'Not sold' }),
        ).toBeNull();
    });

    it('f027 AS3-1 with variants has no price for any of them', () => {
        showForm(['product'], variant('small'), VARIED, FAMILIES);
        expect(within(table()).getAllByLabelText(/^Price of/)).toHaveLength(2);

        pick('Not sold');
        expect(within(table()).queryByText('Price')).toBeNull();
        expect(within(table()).queryByLabelText(/^Price of/)).toBeNull();
        expect(screen.queryByLabelText('Set price for all')).toBeNull();
        expect(within(table()).getAllByLabelText(/^Low at of/)).toHaveLength(2);
        expect(
            within(table())
                .getAllByRole('switch')
                .map((on) => on.getAttribute('aria-label')),
        ).toEqual(['100 ml on', '200 ml on']);

        const { variants } = send();
        expect(variants.variants).toEqual([
            { values: [1], on: true, price_minor: null, low_stock: '2' },
            { values: [2], on: true, price_minor: null, low_stock: null },
        ]);
    });
});

describe('f027 AS3-2 what is not sold is not offered', () => {
    const items = [...LIST, CLEANER];

    it('f027 AS3-2 as an add-on', () => {
        showForm(['service'], undefined, items);
        fireEvent.click(screen.getByRole('button', { name: /Add an add-on/ }));
        const offered = screen.getAllByRole('option').map((o) => o.textContent);
        expect(offered.some((o) => o?.startsWith('New Laces'))).toBe(true);
        expect(offered.some((o) => o?.startsWith('Shoe Cleaner'))).toBe(false);
    });

    it('f027 AS3-2 as a part or a pick of a package', () => {
        showForm(['package'], undefined, items);
        fireEvent.click(screen.getByRole('button', { name: 'Add an item' }));
        fireEvent.keyDown(screen.getAllByRole('combobox').at(-1)!, {
            key: 'Enter',
        });
        const offered = screen.getAllByRole('option').map((o) => o.textContent);
        expect(offered.some((o) => o?.startsWith('New Laces'))).toBe(true);
        expect(offered.some((o) => o?.startsWith('Shoe Cleaner'))).toBe(false);
    });
});

describe('f027 AS3-3 a product that is offered cannot be Not sold', () => {
    it('f027 AS3-3 the refusal is at the setting', () => {
        showForm(
            ['product'],
            LIST.find(({ id }) => id === 'soap'),
        );
        pick('Not sold');
        send();
        const refused = 'It is a pick in Full. Take it out of it first.';
        act(() => server.refuse({ sold: refused }));
        expect(says(group('Sold')!)).toContain(refused);
    });
});

describe('f027 AS3-4 a product that is sold again', () => {
    it('f027 AS3-4 needs a price, which is empty', () => {
        showForm(['product'], CLEANER, [...LIST, CLEANER]);
        expect(priceField()).toBeNull();

        pick('On its own');
        expect((priceField() as HTMLInputElement).value).toBe('');
        send();
        act(() => server.refuse({ price: 'Type a price.' }));
        expect(says(priceField()!)).toContain('Type a price.');

        type('Price', '20');
        expect(send()).toMatchObject({ sold: 'alone', price: '20' });
    });

    it('f027 AS3-4 with variants, each needs one', () => {
        const items = VARIED.map(notSold);
        showForm(
            ['product'],
            items.find(({ id }) => id === 'small'),
            items,
            FAMILIES,
        );
        expect(send().variants.variants[0].price_minor).toBeNull();
        pick('On its own');
        send();
        act(() =>
            server.refuse({
                'variants.variants.1.price_minor': 'Type a price.',
            }),
        );
        expect(
            says(within(table()).getByLabelText('Price of 200 ml')),
        ).toContain('Type a price.');
    });
});

describe.each([
    ['wide', wideWindow],
    ['narrow', narrowWindow],
])('f027 AS3-5 the products that are not sold, on a %s Prices', (_, media) => {
    beforeEach(() => vi.stubGlobal('matchMedia', media));

    const part = (name: string) =>
        document.querySelector<HTMLElement>(`[aria-label='${name}']`);

    it('f027 AS3-5 are together at the end, with the units and what uses them', () => {
        showPrices([CLEANER, ...LIST]);
        const [prices, supplies] = [part('Prices')!, part('Not sold')!];
        expect(
            prices.compareDocumentPosition(supplies) &
                Node.DOCUMENT_POSITION_FOLLOWING,
        ).toBeTruthy();
        expect(screen.getByRole('heading', { name: 'Not sold' })).toBeTruthy();
        expect(prices.textContent).not.toContain('Shoe Cleaner');
        expect(supplies.textContent).toContain('Shoe Cleaner');
        expect(supplies.textContent).toContain('Used by 2 services');
        expect(supplies.textContent).toContain('5,500 ml on hand');
        expect(supplies.textContent).not.toMatch(/₱|null|since/);
        // Its place says it.
        expect(signs('cleaner')).toEqual([]);
    });

    it('f027 AS3-5 with variants show no price for them either', () => {
        showPrices(VARIED.map(notSold), FAMILIES);
        expect(part('Prices')!.textContent).not.toContain(SPRAY.name);
        fireEvent.click(
            within(part('Not sold')!).getByRole('button', {
                name: 'Variants of Linen Spray',
            }),
        );
        const text = part('Not sold')!.textContent!;
        expect(text).toContain('Nothing uses it yet');
        expect(text).toContain('8 bottle on hand');
        expect(text).not.toMatch(/₱|No price/);
    });

    it('f027 AS3-5 are not mentioned when there are none', () => {
        showPrices();
        expect(part('Not sold')).toBeNull();
        expect(screen.queryByText('Not sold')).toBeNull();
    });
});
