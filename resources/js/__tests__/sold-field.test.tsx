import {
    act,
    cleanup,
    fireEvent,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { inShop, server, wideWindow } from './setupPages';
import {
    fakeLayout,
    group,
    named,
    narrowWindow,
    says,
    showForm,
    showPrices,
    signs,
} from './soldForm';

// Where an item is sold: its form and Prices (024 US3).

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

const sold = () => group('Sold');
const on = () =>
    within(sold()!).getByRole('radio', { checked: true }).textContent;
const pick = (name: string) =>
    fireEvent.click(within(sold()!).getByRole('radio', { name }));

function send(button: string) {
    fireEvent.click(screen.getByRole('button', { name: button }));

    return server.sent;
}

describe('where an item is sold', () => {
    it.each([
        ['service', []],
        ['product', ['Not sold']],
    ] as const)(
        'f024 AS3-1 a new %s is sold On its own, and can be set to the others',
        (kind, more) => {
            showForm([kind]);
            expect(
                within(sold()!)
                    .getAllByRole('radio')
                    .map((r) => r.textContent),
            ).toEqual(['On its own', 'Add-on only', 'Choice only', ...more]);
            expect(on()).toBe('On its own');
            expect(says(sold()!)).toBe(
                'On Sell and the Counter. It can be an add-on or a choice too.',
            );

            pick('Add-on only');
            // Pressing the one that is on leaves it on.
            pick('Add-on only');
            expect(says(sold()!)).toBe(
                'Only with an item that offers it as an add-on.',
            );
            expect(send('Add the item')).toMatchObject({ sold: 'add_on' });

            pick('Choice only');
            expect(says(sold()!)).toBe('Only as a pick in a package.');
            const sent = send('Add the item');
            expect(sent).toMatchObject({ sold: 'choice' });
            expect(sent).not.toHaveProperty('one_only');
        },
    );

    it.each(['washer', 'dryer', 'package'] as const)(
        'f024 AS3-1 a %s does not have it',
        (kind) => {
            showForm([kind]);
            expect(sold()).toBeNull();
            expect(send('Add the item')).not.toHaveProperty('sold');
        },
    );

    it('f024 AS3-1 changed to another kind while adding, it starts again', () => {
        showForm(['service', 'product']);
        pick('Add-on only');
        fireEvent.keyDown(screen.getByRole('combobox', { name: 'Sold for' }), {
            key: 'Enter',
        });
        fireEvent.click(screen.getByRole('option', { name: 'Product' }));
        expect(on()).toBe('On its own');
        expect(
            screen
                .getByRole('switch', { name: 'One only' })
                .getAttribute('aria-checked'),
        ).toBe('false');
    });

    it('f024 AS3-4 AS3-5 a refusal is at the setting, in the words of the server', () => {
        showForm(['product'], named('Soap'));
        expect(on()).toBe('Choice only');
        pick('Add-on only');
        send('Save');
        const refused = 'It is a pick in Full. Take it out of it first.';
        act(() => server.refuse({ sold: refused }));
        expect(says(sold()!)).toContain(refused);
    });

    it.each([
        ['wide', wideWindow],
        ['narrow', narrowWindow],
    ])('f024 AS3-6 a %s list says how each is sold', (_, media) => {
        vi.stubGlobal('matchMedia', media);
        showPrices();
        expect(signs('deep')).toEqual([]);
        expect(signs('wash')).toEqual([]);
        expect(signs('water')).toEqual(['Add-on only']);
        expect(signs('soap')).toEqual(['Choice only']);
        expect(signs('rush')).toEqual(['Add-on only', 'Cannot be sold yet']);
        expect(signs('scent')).toEqual(['Choice only', 'Cannot be sold yet']);
    });
});
