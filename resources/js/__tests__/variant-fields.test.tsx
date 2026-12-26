import {
    act,
    cleanup,
    fireEvent,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ItemKind } from '@/types';
import { inShop, server } from './setupPages';
import { fakeLayout, named, says, showForm } from './soldForm';
import {
    cell,
    choose,
    fill,
    option,
    press,
    prices,
    rows,
    send,
    table,
    theSwitch,
    type,
} from './variantForm';

// The variants of a new item, in its form (025 US1).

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

const ADD = 'Add the item';

function newItem(kind: ItemKind = 'product') {
    showForm([kind]);
    fireEvent.click(theSwitch()!);
}

describe('the variants of a new item', () => {
    it('f025 AS1-1 a product and a service have Variants, off; the others do not', () => {
        for (const kind of ['product', 'service'] as const) {
            showForm([kind]);
            expect(theSwitch()!.getAttribute('aria-checked')).toBe('false');
            expect(screen.getByLabelText('Price')).toBeTruthy();
            expect(send(ADD)).not.toHaveProperty('variants');
            cleanup();
        }

        for (const kind of ['washer', 'dryer', 'package'] as const) {
            showForm([kind]);
            expect(theSwitch()).toBeNull();
            cleanup();
        }
    });

    it('f025 AS1-1 an item without variants is saved as before them', () => {
        showForm(['service'], named('Deep Cleaning'));
        expect(theSwitch()!.getAttribute('aria-checked')).toBe('false');
        expect(send()).not.toHaveProperty('variants');
        expect(server.to).toBe('/items/deep');
    });

    it('f025 AS1-2 each value is a row, with units and a low level for a product', () => {
        newItem();
        expect(screen.queryByLabelText('Price')).toBeNull();
        expect(screen.queryByLabelText('Low at')).toBeNull();
        type('Name', 'Linen Spray');
        fill(1, 'Size', '100 ml', '200 ml');
        expect(rows()).toEqual(['100 ml', '200 ml']);
        fireEvent.change(cell('Price', '100 ml'), { target: { value: '120' } });
        fireEvent.change(cell('Price', '200 ml'), {
            target: { value: '200.50' },
        });
        fireEvent.change(cell('On shelf', '200 ml'), {
            target: { value: '3' },
        });
        fireEvent.change(cell('Low at', '200 ml'), { target: { value: '1' } });

        expect(send(ADD)).toMatchObject({
            name: 'Linen Spray',
            variants: {
                options: [
                    {
                        id: null,
                        name: 'Size',
                        values: [
                            { id: null, name: '100 ml' },
                            { id: null, name: '200 ml' },
                        ],
                    },
                ],
                variants: [
                    {
                        values: [1],
                        on: true,
                        price_minor: 12_000,
                        opening: '0',
                        low_stock: null,
                    },
                    {
                        values: [2],
                        on: true,
                        price_minor: 20_050,
                        opening: '3',
                        low_stock: '1',
                    },
                ],
            },
        });
        expect(server.to).toBe('/shops/shop-1/prices');
    });

    it('f025 AS1-2 a service has a price only, and a comma adds values too', () => {
        newItem('service');
        fill(1, 'Type');
        fireEvent.change(within(option(1)).getByLabelText('Values'), {
            target: { value: 'Deep, Premium,' },
        });
        expect(rows()).toEqual(['Deep', 'Premium']);
        expect(within(table()).queryByText('On shelf')).toBeNull();
        expect(send(ADD).variants.variants[0]).toEqual({
            values: [1],
            on: true,
            price_minor: null,
        });
    });

    it('f025 AS1-2 a value that is typed and left without Enter is added too', () => {
        newItem('service');
        fill(1, 'Type', 'Deep');
        const add = within(option(1)).getByLabelText('Values');
        fireEvent.change(add, { target: { value: 'Premium' } });
        const button = screen.getByRole('button', { name: 'Add the type' });
        fireEvent.blur(add, { relatedTarget: button });
        expect(rows()).toEqual(['Deep']);
        fireEvent.blur(add);
        fireEvent.blur(add);
        expect(rows()).toEqual(['Deep', 'Premium']);
    });

    it('f025 AS1-3 up to three options give every combination, and their number', () => {
        newItem();
        fill(1, 'Colour', 'Red', 'Black');
        fireEvent.change(cell('Price', 'Red'), { target: { value: '45' } });
        press('Add another option');
        expect(document.activeElement).toBe(
            screen.getByRole('textbox', { name: 'Option 2' }),
        );
        fill(2, 'Length', '5 m', '10 m');
        expect(within(table()).getByText('4 variants')).toBeTruthy();
        expect(rows()).toEqual([
            'Red, 5 m',
            'Red, 10 m',
            'Black, 5 m',
            'Black, 10 m',
        ]);
        // What was typed for Red is not typed again.
        expect(prices()).toEqual(['45', '45', '', '']);
        press('Add another option');
        fill(3, 'Scent', 'Rose');
        expect(
            screen.queryByRole('button', { name: 'Add another option' }),
        ).toBeNull();
        press('Remove option 2');
        expect(rows()).toEqual(['Red, Rose', 'Black, Rose']);
    });

    it('f025 AS1-3 more than a hundred are counted and not listed', () => {
        newItem();
        const many = (n: number) =>
            Array.from({ length: n }, (_, i) => `v${i}`).join(',') + ',';

        for (const at of [1, 2]) {
            fireEvent.change(within(option(at)).getByLabelText('Values'), {
                target: { value: many(11) },
            });

            if (at === 1) {
                press('Add another option');
            }
        }

        expect(table().textContent).toContain(
            'That makes 121 variants. At most 100 are possible.',
        );
        expect(rows()).toEqual([]);
    });

    it('f025 AS1-4 one price for all, or for all with one value', () => {
        newItem();
        fill(1, 'Colour', 'Red', 'Black');
        type('Set price for all', '40');
        press('Set');
        expect(prices()).toEqual(['40.00', '40.00']);

        press('Add another option');
        fill(2, 'Length', '5 m', '10 m');
        choose('Set price for', 'All 10 m');
        fireEvent.change(
            within(table()).getByLabelText('Price', { exact: true }),
            { target: { value: '80' } },
        );
        press('Set');
        expect(prices()).toEqual(['40.00', '80.00', '40.00', '80.00']);

        fireEvent.change(cell('Price', 'Red, 10 m'), {
            target: { value: '85' },
        });
        expect(prices()).toEqual(['40.00', '85', '40.00', '80.00']);
    });

    it('f025 AS1-5 one that is off needs no price', () => {
        newItem();
        fill(1, 'Size', 'Small', 'Large');
        fireEvent.click(screen.getByRole('switch', { name: 'Large on sale' }));
        expect(within(table()).queryByLabelText('Price of Large')).toBeNull();
        expect(within(table()).getByText('1 off')).toBeTruthy();
        expect(send(ADD).variants.variants[1]).toMatchObject({
            values: [2],
            on: false,
            price_minor: null,
        });
    });

    it('f025 AS1-6 what is wrong is said beside it, and stays with it', () => {
        newItem();
        fill(1, 'Size', 'Small', 'small', 'Large');
        press('Add another option');
        send(ADD);
        act(() =>
            server.refuse({
                'variants.options.0.values.1.name': 'small is there twice.',
                'variants.options.1.name': 'Type a name of 1 to 20 characters.',
                'variants.options.1.values': 'Type 1 to 20 values.',
            }),
        );
        const twice = screen.getByLabelText('Size 2');
        expect(twice.getAttribute('aria-invalid')).toBe('true');
        expect(says(twice)).toBe('small is there twice.');
        expect(says(screen.getByRole('textbox', { name: 'Option 2' }))).toBe(
            'Type a name of 1 to 20 characters.',
        );
        expect(says(within(option(2)).getByLabelText('Values'))).toBe(
            'Type 1 to 20 values.',
        );
        press('Remove Small');
        expect(says(screen.getByLabelText('Size 1'))).toBe(
            'small is there twice.',
        );
    });

    it('f025 AS1-6 a variant without a price is told in its row', () => {
        newItem();
        fill(1, 'Size', 'Small', 'Large');
        send(ADD);
        act(() =>
            server.refuse({
                'variants.variants.1.price_minor':
                    'Type a price, or turn it off.',
                'variants.variants':
                    'Leave at least one variant on. To stop selling all, retire the item.',
            }),
        );
        expect(says(cell('Price', 'Large'))).toBe(
            'Type a price, or turn it off.',
        );
        expect(cell('Price', 'Small').getAttribute('aria-invalid')).toBeNull();
        expect(
            cell('Price', 'Large').closest('[data-slot=field]'),
        ).toBeTruthy();
        expect(table().textContent).toContain('Leave at least one variant on.');
    });

    it('f025 AS1-7 values are put in an order, and sent in it', () => {
        newItem();
        fill(1, 'Size', 'Medium', 'Small', 'Large');
        press('Move Medium down');
        expect(rows()).toEqual(['Small', 'Medium', 'Large']);
        expect(
            screen.getByRole<HTMLButtonElement>('button', {
                name: 'Move Small up',
            }).disabled,
        ).toBe(true);

        const grips = option(1).querySelectorAll('[draggable=true]');
        const items = option(1).querySelectorAll('li');
        fireEvent.dragStart(grips[2]);
        fireEvent.dragOver(items[0]);
        fireEvent.dragEnd(grips[2]);
        expect(rows()).toEqual(['Large', 'Small', 'Medium']);
        expect(send(ADD).variants.options).toMatchObject([
            {
                values: [
                    { name: 'Large' },
                    { name: 'Small' },
                    { name: 'Medium' },
                ],
            },
        ]);
    });
});
