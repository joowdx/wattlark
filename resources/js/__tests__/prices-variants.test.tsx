import {
    act,
    cleanup,
    fireEvent,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { inShop, server, wideWindow } from './setupPages';
import { fakeLayout, narrowWindow, showPrices } from './soldForm';
import { FAMILIES, press, VARIED } from './variantForm';

// An item with variants on Prices (025 US1, US4).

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

const row = (id: string) => document.getElementById(`item-${id}`)!;
const show = (items = VARIED) => showPrices(items, FAMILIES);

/** Presses an action, which is in the menu of `of` in a narrow window. */
function pressOn(narrow: boolean, action: string, of: string) {
    if (narrow) {
        fireEvent.keyDown(
            screen.getByRole('button', { name: `Actions for ${of}` }),
            { key: 'Enter' },
        );
        fireEvent.click(screen.getByRole('menuitem', { name: action }));
    } else {
        press(`${action} ${of}`);
    }
}

const WINDOWS = [
    ['wide', wideWindow],
    ['narrow', narrowWindow],
] as const;

describe('an item with variants on Prices', () => {
    it.each(WINDOWS)(
        'f025 AS1-8 a %s list has one row with the range, which opens to the variants',
        (_, media) => {
            vi.stubGlobal('matchMedia', media);
            show();
            // What is off does not count for the range.
            expect(row('shoes').textContent).toContain('₱299.00 to ₱499.00');
            expect(row('shoes').textContent).toContain('4 variants');
            expect(row('spray').textContent).toContain('₱120.00 to ₱200.00');
            expect(screen.queryByText('Deep, White')).toBeNull();
            expect(
                screen.getByRole('list', { name: 'Add-ons of Shoe Cleaning' })
                    .textContent,
            ).toBe('Water RepellentNot for PremiumNew Laces');

            press('Variants of Shoe Cleaning');
            expect(row('deep-c').textContent).toContain('₱299.00');
            expect(row('deep-w').textContent).toContain('Off');
            expect(row('shoes-premium-white').textContent).toContain(
                'No price',
            );
            press('Variants of Linen Spray');
            expect(row('large').textContent).toContain('3 on hand · Low');
        },
    );

    it('f025 AS1-8 an item is counted once', () => {
        show();
        expect(
            screen.getByText(new RegExp(`${VARIED.length - 3} items`)),
        ).toBeTruthy();
    });

    it.each(WINDOWS)(
        'f025 AS4-5 in a %s list one variant is retired and put back',
        (size, media) => {
            vi.stubGlobal('matchMedia', media);
            show();
            press('Variants of Shoe Cleaning');
            pressOn(
                size === 'narrow',
                'Put back',
                'Shoe Cleaning, Deep, White',
            );
            expect(server.to).toBe('/items/deep-w');
            expect(server.sent).toEqual({ active: '1' });
            act(() => server.save({}));

            pressOn(
                size === 'narrow',
                'Retire',
                'Shoe Cleaning, Deep, Colored',
            );
            expect(
                screen.getByRole('alertdialog', {
                    name: 'Retire Shoe Cleaning, Deep, Colored?',
                }),
            ).toBeTruthy();
            press('Retire');
            expect(server.to).toBe('/items/deep-c');
            expect(server.sent).toEqual({ active: '0' });
        },
    );

    it('f025 AS4-5 one that never had a price gets it in the form', () => {
        show();
        press('Variants of Shoe Cleaning');
        press('Put back Shoe Cleaning, Premium, White');
        expect(
            screen.getByRole('dialog', { name: 'Edit Shoe Cleaning' }),
        ).toBeTruthy();
    });

    it('f025 AS4-6 retiring names what offers it, and says which package has it', () => {
        show();
        press('Variants of Linen Spray');
        press('Retire Linen Spray, 100 ml');
        const question = screen.getByRole('alertdialog');
        expect(question.textContent).toContain(
            'Premium Cleaning will no longer offer it.',
        );
        press('Retire');
        act(() => server.refuse({ active: 'Linen Spray, 100 ml is in Full.' }));
        expect(within(question).getByRole('alert').textContent).toBe(
            'Linen Spray, 100 ml is in Full.',
        );
    });

    it('f025 AS4-7 the last one on is not retired, and the answer says what to do', () => {
        show();
        press('Variants of Linen Spray');
        press('Retire Linen Spray, 200 ml');
        press('Retire');
        const why =
            'Leave at least one variant on. To stop selling all, retire the item.';
        act(() => server.refuse({ active: why }));
        expect(screen.getByRole('alert').textContent).toBe(why);
    });

    it('f025 AS4-8 the item is retired and put back as a whole', () => {
        show();
        press('Retire Linen Spray');
        // Whatever offers one of its variants stops offering it.
        expect(screen.getByRole('alertdialog').textContent).toContain(
            'Premium Cleaning will no longer offer it.',
        );
        press('Retire');
        expect(server.to).toBe('/items/small/variants');
        expect(server.sent).toEqual({ active: '0' });
        cleanup();

        show(
            VARIED.map((i) =>
                i.family === 'spray' ? { ...i, active: false } : i,
            ),
        );
        fireEvent.click(screen.getByRole('radio', { name: /Retired/ }));
        expect(row('spray').textContent).toContain('Retired');
        press('Put back Linen Spray');
        expect(server.to).toBe('/items/small/variants');
        expect(server.sent).toEqual({ active: '1' });
    });
});
