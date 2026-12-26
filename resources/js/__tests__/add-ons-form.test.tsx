import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import RetireItem from '@/components/RetireItem';
import type { ItemKind } from '@/types';
import { inShop, server, wideWindow } from './setupPages';
import {
    fakeLayout,
    LIST,
    named,
    narrowWindow,
    says,
    showForm,
    showPrices,
} from './soldForm';

// What an item offers, in its form and on Prices (024 US1).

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

const field = () => screen.queryByRole('group', { name: 'Add-ons' });
const offered = () =>
    within(field()!)
        .queryAllByRole('listitem')
        .map((row) => row.textContent);
const opener = () =>
    within(field()!).getByRole('button', { name: 'Add an add-on' });
const option = (name: RegExp) => screen.getByRole('option', { name });
const oneOnly = () => screen.queryByRole('switch', { name: 'One only' });

function send(button: string) {
    fireEvent.click(screen.getByRole('button', { name: button }));

    return server.sent;
}

describe('what an item offers, in its form', () => {
    it.each(['washer', 'dryer', 'service', 'package'] as ItemKind[])(
        'f024 AS1-1 a new %s has no add-ons, and any number can be picked',
        (kind) => {
            showForm([kind]);
            expect(offered()).toEqual([]);

            fireEvent.click(opener());
            expect(option(/Water Repellent/).textContent).toContain('₱120.00');
            fireEvent.click(option(/Water Repellent/));
            // The list stays open for the next one.
            fireEvent.click(option(/New Laces/));
            expect(option(/New Laces/).getAttribute('aria-checked')).toBe(
                'true',
            );
            fireEvent.keyDown(option(/New Laces/), { key: 'Escape' });

            expect(offered()).toEqual([
                'Water Repellent₱120.00',
                'New Laces₱80.00',
            ]);
            expect(send('Add the item')).toMatchObject({
                add_ons: ['water', 'laces'],
            });
        },
    );

    it('f024 AS1-2 the form of a product has no add-ons', () => {
        showForm(['product']);
        expect(field()).toBeNull();
        expect(send('Add the item')).not.toHaveProperty('add_ons');
        cleanup();

        showForm(['product'], named('New Laces'));
        expect(field()).toBeNull();
        expect(send('Save')).not.toHaveProperty('add_ons');
    });

    it('f024 AS1-3 the list has only what can be an add-on of this item', () => {
        showForm(['service'], named('Deep Cleaning'));
        fireEvent.click(opener());
        expect(screen.getAllByRole('option').map((o) => o.textContent)).toEqual(
            [
                'Premium Cleaning₱499.00',
                'Water Repellent₱120.00',
                'New Laces₱80.00',
                'Rush Service₱100.00',
            ],
        );

        fireEvent.change(screen.getByRole('combobox'), {
            target: { value: 'rush' },
        });
        expect(screen.getAllByRole('option').map((o) => o.textContent)).toEqual(
            ['Rush Service₱100.00'],
        );
    });

    it('f024 AS1-5 add-ons are added and removed, and saved in their order', () => {
        showForm(['service'], named('Deep Cleaning'));
        expect(offered()).toEqual([
            'Water Repellent₱120.00',
            'New Laces₱80.00',
        ]);

        fireEvent.click(
            screen.getByRole('button', { name: 'Remove Water Repellent' }),
        );
        // The button that had the focus is gone: the next one has it.
        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Remove New Laces' }),
        );
        fireEvent.click(opener());
        fireEvent.click(option(/Rush Service/));
        fireEvent.keyDown(option(/Rush Service/), { key: 'Escape' });
        expect(send('Save')).toMatchObject({ add_ons: ['laces', 'rush'] });

        act(() => server.refuse({ 'add_ons.1': 'Rush Service is retired.' }));
        const remove = screen.getByRole('button', {
            name: 'Remove Rush Service',
        });
        expect(says(remove)).toBe('Rush Service is retired.');
        // It stays with its item when the one before it goes.
        fireEvent.click(
            screen.getByRole('button', { name: 'Remove New Laces' }),
        );
        expect(offered()).toEqual([
            'Rush Service₱100.00Rush Service is retired.',
        ]);
    });

    it('f024 AS1-5 the last add-on can be removed', () => {
        showForm(['service'], {
            ...named('Deep Cleaning'),
            add_ons: ['water'],
        });
        fireEvent.click(
            screen.getByRole('button', { name: 'Remove Water Repellent' }),
        );
        expect(document.activeElement).toBe(opener());
        expect(send('Save')).toMatchObject({ add_ons: [] });
    });

    it('f024 AS1-8 One only is on for a new service and off for a new product', () => {
        for (const [kind, on] of [
            ['service', true],
            ['product', false],
        ] as const) {
            showForm([kind]);
            expect(oneOnly()!.getAttribute('aria-checked')).toBe(String(on));
            expect(says(oneOnly()!)).toBe('A single item can have it once.');
            fireEvent.click(oneOnly()!);
            expect(send('Add the item')).toMatchObject({
                one_only: on ? '0' : '1',
            });
            cleanup();
        }

        for (const kind of ['washer', 'dryer', 'package'] as const) {
            showForm([kind]);
            expect(oneOnly()).toBeNull();
            expect(send('Add the item')).not.toHaveProperty('one_only');
            cleanup();
        }

        showForm(['product'], named('Soap'));
        expect(oneOnly()).toBeNull();
    });
});

describe('what an item offers, on Prices', () => {
    it.each([
        ['wide', wideWindow],
        ['narrow', narrowWindow],
    ])(
        'f024 AS1-4 a %s list has the add-ons of an item with it',
        (_, media) => {
            vi.stubGlobal('matchMedia', media);
            showPrices();
            const list = screen.getByRole('list', {
                name: 'Add-ons of Deep Cleaning',
            });
            expect(document.getElementById('item-deep')!.contains(list)).toBe(
                true,
            );
            expect(
                within(list)
                    .getAllByRole('listitem')
                    .map((a) => a.textContent),
            ).toEqual(['Water Repellent', 'New Laces']);
            expect(
                screen.queryByRole('list', {
                    name: 'Add-ons of Premium Cleaning',
                }),
            ).toBeNull();
        },
    );

    it('f024 AS1-7 retiring an item first names those that offer it', () => {
        showPrices();
        fireEvent.click(
            screen.getByRole('button', { name: 'Retire Water Repellent' }),
        );
        expect(
            within(screen.getByRole('alertdialog')).getByText(
                /Deep Cleaning and Premium Cleaning will no longer offer it\./,
            ),
        ).toBeTruthy();
        cleanup();

        for (const offeredBy of [undefined, []]) {
            render(
                <RetireItem
                    name="Wash"
                    item={{ offered_by: offeredBy }}
                    onRetire={() => {}}
                    onClose={() => {}}
                />,
            );
            expect(screen.queryByText(/no longer offer/)).toBeNull();
            cleanup();
        }
    });

    it('f024 AS1-4 an add-on that is not on the list any more is left out', () => {
        showPrices(LIST.filter((i) => i.id !== 'laces'));
        expect(
            screen.getByRole('list', { name: 'Add-ons of Deep Cleaning' })
                .textContent,
        ).toBe('Water Repellent');
    });
});
