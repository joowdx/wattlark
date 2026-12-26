import { fireEvent, screen, within } from '@testing-library/react';
import type { Family } from '@/lib/variants';
import type { CatalogueItem } from '@/types';
import { server } from './setupPages';
import { LIST, sold } from './soldForm';

// A price list with items that have variants, and what the tests of their form do (025 US1, US4).

const values = (...names: string[]) =>
    names.map((name) => ({ id: name.toLowerCase().replace(' ', ''), name }));

export const SPRAY: Family = {
    id: 'spray',
    name: 'Linen Spray',
    options: [{ id: 'size', name: 'Size', values: values('100 ml', '200 ml') }],
};

export const SHOES: Family = {
    id: 'shoes',
    name: 'Shoe Cleaning',
    options: [
        { id: 'type', name: 'Type', values: values('Deep', 'Premium') },
        { id: 'colour', name: 'Colour', values: values('Colored', 'White') },
    ],
};

const shoe = (id: string, name: string, price: number, of: string[]) =>
    sold(id, `Shoe Cleaning, ${name}`, 'service', price, {
        family: 'shoes',
        values: of,
        add_ons: ['water', 'laces'],
        not_for: { water: ['premium'] },
    });

/** Of the shoes, Premium in White was never on. */
export const VARIED: CatalogueItem[] = [
    ...LIST,
    sold('small', 'Linen Spray, 100 ml', 'product', 120, {
        family: 'spray',
        values: ['100ml'],
        unit: 'bottle',
        on_hand: 8,
        low_stock: 2,
        was_sold: true,
        in_use: true,
        offered_by: ['Premium Cleaning'],
    }),
    sold('large', 'Linen Spray, 200 ml', 'product', 200, {
        family: 'spray',
        values: ['200ml'],
        unit: 'bottle',
        on_hand: 3,
        low: true,
    }),
    shoe('deep-c', 'Deep, Colored', 299, ['deep', 'colored']),
    {
        ...shoe('deep-w', 'Deep, White', 349, ['deep', 'white']),
        active: false,
    },
    shoe('prem-c', 'Premium, Colored', 499, ['premium', 'colored']),
];

export const FAMILIES = [SPRAY, SHOES];

export const variant = (id: string) => VARIED.find((i) => i.id === id)!;

export const theSwitch = () =>
    screen.queryByRole('switch', { name: 'Variants' });

export const type = (label: string | RegExp, value: string) =>
    fireEvent.change(screen.getByRole('textbox', { name: label }), {
        target: { value },
    });

export const press = (name: string | RegExp) =>
    fireEvent.click(screen.getByRole('button', { name }));

export const option = (at: number) =>
    screen.getByRole('region', { name: `Option ${at}` });

/** Names the option at this place, and adds values to it. */
export function fill(at: number, name: string, ...names: string[]) {
    fireEvent.change(
        within(option(at)).getByRole('textbox', { name: `Option ${at}` }),
        {
            target: { value: name },
        },
    );

    for (const value of names) {
        const add = within(option(at)).getByLabelText('Values');
        fireEvent.change(add, { target: { value } });
        fireEvent.keyDown(add, { key: 'Enter' });
    }
}

export const table = () => screen.getByRole('region', { name: 'All variants' });

/** The names of the rows, in their order. */
export const rows = () =>
    within(table())
        .queryAllByRole('switch')
        .map((on) => on.getAttribute('aria-label')!.replace(' on sale', ''));

export const cell = (what: string, of: string) =>
    within(table()).getByLabelText<HTMLInputElement>(`${what} of ${of}`);

export const prices = () =>
    rows().map(
        (name) =>
            within(table()).queryByLabelText<HTMLInputElement>(
                `Price of ${name}`,
            )?.value ?? null,
    );

/** Saves, and gives what was sent. */
export function send(button = 'Save') {
    press(button);

    return server.sent as Record<string, unknown> & {
        variants: {
            options: unknown[];
            variants: Record<string, unknown>[];
            present: unknown[];
            not_for: unknown[];
        };
    };
}

/** Chooses `name` in the list of the field with this label. */
export function choose(label: string, name: string) {
    fireEvent.keyDown(screen.getByLabelText(label), { key: 'Enter' });
    fireEvent.click(screen.getByRole('option', { name }));
}
