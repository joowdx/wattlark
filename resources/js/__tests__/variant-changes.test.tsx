import {
    act,
    cleanup,
    fireEvent,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { inShop, server } from './setupPages';
import { fakeLayout, named, says, showForm } from './soldForm';
import {
    cell,
    choose,
    FAMILIES,
    fill,
    press,
    prices,
    rows,
    send,
    table,
    theSwitch,
    type,
    variant,
    VARIED,
} from './variantForm';

// The form of an item that is in use, and gets or has variants (025 US4), and its add-ons (US5).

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

const show = (id: string) =>
    showForm(['service'], variant(id), VARIED, FAMILIES);
const notFor = (says: string) =>
    screen.getByRole('button', { name: `Water Repellent: ${says}, change` });

describe('the form of an item that gets or has variants', () => {
    it('f025 AS4-1 an item in use is asked which variant it has been until now', () => {
        const laces = {
            ...named('New Laces'),
            on_hand: 14,
            low_stock: 3,
            was_sold: true,
            in_use: true,
        };
        showForm(['product'], laces);
        fireEvent.click(theSwitch()!);
        fill(1, 'Length', 'Short', 'Long');
        expect(prices()).toEqual(['', '']);
        choose('Until now it was', 'Long');
        // That one keeps the price and the stock; the other starts with none.
        expect(prices()).toEqual(['', '80.00']);
        expect(cell('Low at', 'Long').value).toBe('3');
        expect(cell('On shelf', 'Short').value).toBe('0');
        expect(within(table()).queryByLabelText('On shelf of Long')).toBeNull();
        expect(within(table()).getByText('14')).toBeTruthy();

        const { variants } = send();
        expect(server.to).toBe('/items/laces/variants');
        expect(variants.present).toEqual([2]);
        expect(variants.variants[1]).not.toHaveProperty('opening');
    });

    it('f025 AS4-1 without an answer the question says so, and one not in use is not asked', () => {
        showForm(['product'], { ...named('New Laces'), in_use: true });
        fireEvent.click(theSwitch()!);
        fill(1, 'Length', 'Short');
        expect(send().variants.present).toEqual([null]);
        act(() =>
            server.refuse({
                'variants.present': 'Say which one it has been until now.',
            }),
        );
        expect(says(screen.getByLabelText('Until now it was'))).toBe(
            'Say which one it has been until now.',
        );
        cleanup();

        showForm(['product'], named('New Laces'));
        fireEvent.click(theSwitch()!);
        fill(1, 'Length', 'Short');
        expect(screen.queryByLabelText('Until now it was')).toBeNull();
    });

    it('f025 AS4-2 a new value has its own rows, and the others stay', () => {
        show('small');
        expect(
            screen.getByRole<HTMLInputElement>('textbox', { name: 'Name' })
                .value,
        ).toBe('Linen Spray');
        expect(prices()).toEqual(['120.00', '200.00']);
        fill(1, 'Size', '300 ml');
        expect(prices()).toEqual(['120.00', '200.00', '']);
        const { variants } = send();
        expect(server.to).toBe('/items/small/variants');
        expect(variants.options).toEqual([
            {
                id: 'size',
                name: 'Size',
                values: [
                    { id: '100ml', name: '100 ml' },
                    { id: '200ml', name: '200 ml' },
                    { id: null, name: '300 ml' },
                ],
            },
        ]);
        expect(variants.variants[0]).toEqual({
            values: [1],
            on: true,
            price_minor: 12_000,
            low_stock: '2',
        });
    });

    it('f025 AS4-2 a combination that was never on, or is retired, starts as off', () => {
        show('deep-c');
        expect(rows()).toEqual([
            'Deep, Colored',
            'Deep, White',
            'Premium, Colored',
            'Premium, White',
        ]);
        expect(prices()).toEqual(['299.00', null, '499.00', null]);
        fireEvent.click(
            screen.getByRole('switch', { name: 'Deep, White on sale' }),
        );
        expect(prices()).toEqual(['299.00', '349.00', '499.00', null]);
    });

    it('f025 AS4-3 a new option asks which value the present ones have', () => {
        show('small');
        press('Add another option');
        fill(2, 'Scent', 'Rose', 'Lemon');
        choose('Until now it was', 'Rose');
        expect(rows()).toEqual([
            '100 ml, Rose',
            '100 ml, Lemon',
            '200 ml, Rose',
            '200 ml, Lemon',
        ]);
        expect(prices()).toEqual(['120.00', '', '200.00', '']);
        expect(send().variants.present).toEqual([1]);
    });

    it('f025 AS4-3 what was typed before a new option stays with the present one', () => {
        show('small');
        fireEvent.change(cell('Price', '100 ml'), { target: { value: '125' } });
        press('Add another option');
        fill(2, 'Scent', 'Rose', 'Lemon');
        choose('Until now it was', 'Rose');
        expect(prices()).toEqual(['125', '125', '200.00', '']);
        expect(cell('Low at', '100 ml, Rose').value).toBe('2');
    });

    it('f025 AS4-5 without one of its options each keeps the first that it was', () => {
        show('deep-c');
        press('Remove option 2');
        expect(rows()).toEqual(['Deep', 'Premium']);
        expect(prices()).toEqual(['299.00', '499.00']);
        expect(send().variants.variants).toEqual([
            { values: [1], on: true, price_minor: 29_900 },
            { values: [2], on: true, price_minor: 49_900 },
        ]);
    });

    it('f025 AS4-4 an option and a value are renamed in place', () => {
        show('small');
        type('Size 2', '250 ml');
        type('Option 1', 'Bottle');
        expect(rows()).toEqual(['100 ml', '250 ml']);
        expect(prices()).toEqual(['120.00', '200.00']);
        expect(send().variants.options).toMatchObject([
            {
                id: 'size',
                name: 'Bottle',
                values: [{ id: '100ml' }, { id: '200ml', name: '250 ml' }],
            },
        ]);
    });

    it('f025 AS4-5 a value that was sold stays, and the form says why', () => {
        show('small');
        press('Remove 100 ml');
        expect(rows()).toEqual(['100 ml', '200 ml']);
        expect(says(screen.getByLabelText('Size 1'))).toBe(
            '100 ml was sold already. Retire it instead.',
        );
        type('Size 1', '120 ml');
        expect(screen.queryByText(/was sold already/)).toBeNull();
        press('Remove 200 ml');
        expect(rows()).toEqual(['120 ml']);
        expect(theSwitch()!).toHaveProperty('disabled', true);
        expect(says(theSwitch()!)).toMatch(/^Stays on, /);
    });

    it('f025 AS4-5 variants of which none was sold are turned off again', () => {
        show('deep-c');
        fireEvent.click(theSwitch()!);
        expect(screen.getByLabelText<HTMLInputElement>('Price').value).toBe(
            '299.00',
        );
        const sent = send();
        expect(sent).toMatchObject({ variants: null, price: '299.00' });
        expect(server.to).toBe('/items/deep-c/variants');
        act(() =>
            server.refuse({
                variants: 'Deep, Colored was sold already. Retire it instead.',
            }),
        );
        expect(says(theSwitch()!)).toContain('Deep, Colored was sold already.');
    });
});

describe('the form of a retired item', () => {
    it('f025 AS4-8 the variants that come back with it are on', () => {
        const retired = VARIED.map((item) =>
            item.family === 'shoes'
                ? { ...item, active: false, retired_with_item: item.active }
                : item,
        );
        showForm(
            ['service'],
            retired.find(({ id }) => id === 'deep-c'),
            retired,
            FAMILIES,
        );
        const { variants } = send().variants;
        expect(variants.map(({ on }) => on)).toEqual([
            true,
            false,
            true,
            false,
        ]);
    });
});

describe('the add-ons of an item with variants', () => {
    it('f025 AS5-4 each can be left out for some values', () => {
        show('deep-c');
        fireEvent.keyDown(notFor('Not for Premium'), { key: 'Enter' });
        fireEvent.click(
            screen.getByRole('menuitemcheckbox', { name: 'White' }),
        );
        fireEvent.click(
            screen.getByRole('menuitemcheckbox', { name: 'Premium' }),
        );
        fireEvent.keyDown(screen.getByRole('menu'), { key: 'Escape' });
        expect(notFor('Not for White')).toBeTruthy();
        expect(
            screen.getByRole('button', { name: 'New Laces: For all, change' }),
        ).toBeTruthy();
        const sent = send();
        expect(sent.add_ons).toEqual(['water', 'laces']);
        expect(sent.variants.not_for).toEqual([
            { add_on: 'water', option: 2, value: 2 },
        ]);
    });

    it('f025 AS5-4 an item without variants has no values to leave out', () => {
        showForm(['service'], named('Deep Cleaning'), VARIED, FAMILIES);
        expect(screen.queryByRole('button', { name: /change$/ })).toBeNull();
    });

    it('f025 AS5-1 a variant is picked by itself with its price, never the item', () => {
        showForm(['service'], named('Premium Cleaning'), VARIED, FAMILIES);
        press('Add an add-on');
        fireEvent.change(screen.getByRole('combobox'), {
            target: { value: 'linen' },
        });
        expect(screen.getAllByRole('option').map((o) => o.textContent)).toEqual(
            ['Linen Spray, 100 ml₱120.00', 'Linen Spray, 200 ml₱200.00'],
        );
        cleanup();

        // Nor is a variant an add-on of its own item.
        show('deep-c');
        press('Add an add-on');
        expect(
            screen.queryByRole('option', { name: /Shoe Cleaning/ }),
        ).toBeNull();
    });
});
