import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import SaleForm from '@/components/SaleForm';
import { startingAsks } from '@/lib/asks';
import type { Family } from '@/lib/variants';
import type { CounterRow } from '@/types';

// What a sale at the owner's Counter uses (027 US2), and products that are not sold (US3).

const posted = vi.hoisted(() => [] as Record<string, unknown>[]);

vi.mock('@inertiajs/react', async () => {
    const React = await import('react');

    return {
        Link: (props: ComponentProps<'a'>) => <a {...props} />,
        useForm: <T extends Record<string, unknown>>(initial: T) => {
            const [data, setAll] = React.useState(initial);
            const transform = React.useRef(
                (d: T) => d as Record<string, unknown>,
            );

            return {
                data,
                errors: {},
                processing: false,
                setData: (key: keyof T, value: unknown) =>
                    setAll((d) => ({ ...d, [key]: value })),
                transform: (fn: (d: T) => Record<string, unknown>) => {
                    transform.current = fn;
                },
                post: () => posted.push(transform.current(data)),
                reset: () => setAll(initial),
            };
        },
    };
});

beforeEach(() => posted.splice(0));
afterEach(cleanup);

const item = (
    id: string,
    kind: CounterRow['kind'],
    more: Partial<CounterRow> = {},
): CounterRow => ({
    id,
    kind,
    name: id,
    price: { minor: 1_000, text: '₱10.00' },
    ...startingAsks(kind),
    tracked: false,
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
    ...more,
});
const uses = (item_id: string, amount: number) => ({
    uses: [{ item_id, amount }],
});
const WASH = item('Wash', 'washer', uses('Ariel', 1));
const SHOES = item('Shoes', 'service', {
    ...uses('Cleaner', 20),
    add_ons: [
        { id: 'Laces', not_for: [] },
        { id: 'Cleaner', not_for: [] },
    ],
});
const LACES = item('Laces', 'service', { sold: 'add_on' });
const CLEANER = item('Cleaner', 'product', {
    unit: 'ml',
    on_hand: 30,
    sold: 'not_sold',
    price: null,
});
const ariel = (on_hand: number) =>
    item('Ariel', 'product', { unit: 'sachet', on_hand, low: false });
const box = (left_out: CounterRow['left_out'] = []) =>
    item('Full', 'package', {
        parts: [
            { name: null, quantity: 1, items: ['Wash'], usual: 'Wash' },
            {
                name: 'Extra',
                quantity: 1,
                items: ['Ariel', 'Cleaner'],
                usual: 'Ariel',
            },
        ],
        left_out,
    });

const counter = (...items: CounterRow[]) => sell(items);
const sell = (items: CounterRow[], families: Family[] = []) =>
    render(
        <SaleForm
            shopId="shop-1"
            shiftId={null}
            items={items}
            families={families}
            currency="PHP"
            methods={[]}
            names={[]}
            photoLimit={{ bytes: 1000, message: '' }}
            submitKey="k1"
        />,
    );
const cards = () =>
    within(
        screen.getByRole('region', { name: 'Items' }),
    ).getAllByRole<HTMLButtonElement>('button');
const card = (name: string) =>
    cards().find((c) => c.textContent?.startsWith(name))!;
const add = (name: string, times = 1) => {
    for (let i = 0; i < times; i += 1) {
        fireEvent.click(card(name));
    }
};
const record = () =>
    screen.getByRole<HTMLButtonElement>('button', { name: 'Record sale' });
const warnings = () =>
    screen.queryAllByText(/left in stock$/).map((p) => p.textContent);
const type = (label: string, value: string, at = 0) =>
    fireEvent.change(screen.getAllByLabelText(label)[at], {
        target: { value },
    });

describe('f027 AS2-6 what is used asks for nothing', () => {
    it('f027 AS2-6 takes one tap and is not listed in the sale nor sent', () => {
        counter(WASH, ariel(24));
        add('Wash');

        const lines = screen.getByRole('list', { name: 'This sale' });
        expect(lines.children).toHaveLength(1);
        expect(lines.textContent).not.toContain('Ariel');
        expect(warnings()).toEqual([]);

        fireEvent.submit(screen.getByRole('form', { name: 'New sale' }));
        expect(JSON.stringify(posted[0])).not.toContain('Ariel');
    });

    it('f027 AS2-6 the cards go down with what is sold and used', () => {
        counter(WASH, ariel(24));
        add('Wash', 2);
        add('Ariel');
        expect(card('Ariel').textContent).toContain('21 on hand');
    });
});

describe('f027 AS2-9 the units of variants go down with what the sale uses', () => {
    const SPRAY: Family = {
        id: 'spray',
        name: 'Linen Spray',
        options: [
            {
                id: 'size',
                name: 'Size',
                values: [
                    { id: 's100', name: '100 ml' },
                    { id: 's200', name: '200 ml' },
                ],
            },
        ],
    };
    const spray = (value: string, name: string, on_hand: number) =>
        item(value, 'product', {
            name: `Linen Spray, ${name}`,
            family: 'spray',
            values: [value],
            on_hand,
            low: false,
        });
    const IRON = item('Ironing', 'service', uses('s200', 1));
    const tiles = () =>
        within(screen.getByRole('dialog'))
            .getAllByRole<HTMLButtonElement>('radio')
            .map((tile) => [tile.textContent, tile.disabled]);
    const search = (words: string) =>
        fireEvent.change(
            screen.getByRole('textbox', { name: 'Search items' }),
            { target: { value: words } },
        );
    const found = () =>
        within(screen.getByRole('list', { name: 'Found' }))
            .getAllByRole<HTMLButtonElement>('button')
            .map((row) => [row.textContent, row.disabled]);

    it('f027 AS2-9 on the tiles and in what the search finds', () => {
        sell(
            [IRON, spray('s100', '100 ml', 10), spray('s200', '200 ml', 2)],
            [SPRAY],
        );
        add('Ironing');
        fireEvent.click(card('Linen Spray'));
        expect(tiles()).toEqual([
            ['100 ml₱10.0010 on hand', false],
            ['200 ml₱10.001 on hand', false],
        ]);
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });

        search('spray');
        expect(found()).toEqual([
            ['Linen Spray, 100 ml10 on hand₱10.00', false],
            ['Linen Spray, 200 ml1 on hand₱10.00', false],
        ]);
    });

    it('f027 AS2-9 stops at 0, and what is used stops nothing', () => {
        sell(
            [IRON, spray('s100', '100 ml', 0), spray('s200', '200 ml', 2)],
            [SPRAY],
        );
        add('Ironing', 3);
        fireEvent.click(card('Linen Spray'));
        expect(tiles()).toEqual([
            ['100 ml₱10.00None on hand', true],
            ['200 ml₱10.000 on hand', false],
        ]);
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });

        search('200');
        expect(found()).toEqual([
            ['Linen Spray, 200 mlNone on hand₱10.00', false],
        ]);
        fireEvent.click(
            within(screen.getByRole('list', { name: 'Found' })).getByRole(
                'button',
            ),
        );
        expect(record().disabled).toBe(false);
        expect(warnings()).toEqual([
            'Linen Spray, 200 ml: only 1 left in stock',
        ]);
    });
});

describe('f027 AS2-7 too little of what is used warns', () => {
    it('f027 AS2-7 says what is short and how much is left, and can be recorded', () => {
        counter(WASH, ariel(0));
        add('Wash');
        expect(warnings()).toEqual(['Ariel: none left in stock']);
        expect(record().disabled).toBe(false);
    });

    it('f027 AS2-7 says how many there are when they are too few', () => {
        counter(WASH, ariel(1));
        add('Wash');
        expect(warnings()).toEqual([]);
        add('Wash');
        expect(warnings()).toEqual(['Ariel: only 1 left in stock']);
        expect(record().disabled).toBe(false);
    });

    it('f027 AS2-7 below zero there is none left', () => {
        counter(WASH, ariel(-3));
        add('Wash');
        expect(warnings()).toEqual(['Ariel: none left in stock']);
    });

    it('f027 AS2-7 says a measure with its unit', () => {
        counter(SHOES, CLEANER);
        add('Shoes', 2);
        expect(warnings()).toEqual(['Cleaner: only 30 ml left in stock']);
    });

    it('f027 AS2-7 is read out, above the total', () => {
        counter(WASH, ariel(0));
        add('Wash');
        const warning = screen.getByText('Ariel: none left in stock');
        expect(warning.closest('[aria-live=polite]')).toBeTruthy();
        expect(warning.closest('[role=alert]')).toBeNull();
        expect(
            warning.compareDocumentPosition(screen.getByText('Total')) &
                Node.DOCUMENT_POSITION_FOLLOWING,
        ).toBeTruthy();
    });

    it('f027 AS2-7 a package does not warn for what it leaves out', () => {
        counter(WASH, ariel(1), box([{ part: 'Wash', item_id: 'Ariel' }]));
        add('Full');
        expect(warnings()).toEqual([]);
        expect(record().disabled).toBe(false);

        cleanup();
        counter(WASH, ariel(1), box());
        add('Full');
        expect(warnings()).toEqual(['Ariel: none left in stock']);
    });
});

describe('f027 AS2-9 only what is sold is refused', () => {
    it('f027 AS2-9 the last one can be sold beside a wash that uses it', () => {
        counter(WASH, ariel(1));
        add('Wash');
        expect(card('Ariel').textContent).toContain('None on hand');
        expect(card('Ariel').disabled).toBe(false);

        add('Ariel');
        expect(warnings()).toEqual(['Ariel: none left in stock']);
        expect(record().disabled).toBe(false);
    });

    it('f027 AS2-9 two are refused, because one is there to sell', () => {
        counter(WASH, ariel(1));
        add('Wash');
        add('Ariel');
        expect(card('Ariel').disabled).toBe(true);

        type('Quantity', '2', 1);
        expect(screen.getByText('Only 1 Ariel left')).toBeTruthy();
        expect(record().disabled).toBe(true);
    });
});

describe('f027 AS3-2 a product that is not sold', () => {
    it('f027 AS3-2 is no card, no add-on and no pick', () => {
        counter(WASH, SHOES, LACES, CLEANER, ariel(5), box());
        expect(cards().map((c) => c.textContent)).toHaveLength(4);
        expect(card('Cleaner')).toBeUndefined();

        add('Shoes');
        fireEvent.click(
            screen.getByRole('button', { name: 'Add-ons of Shoes' }),
        );
        const addOns = within(screen.getByRole('dialog'));
        expect(addOns.getByText('Laces')).toBeTruthy();
        expect(addOns.queryByText('Cleaner')).toBeNull();
        fireEvent.click(addOns.getByRole('button', { name: 'Done' }));

        add('Full');
        fireEvent.click(
            screen.getByRole('button', { name: 'Extra: Ariel, change' }),
        );
        expect(screen.getByRole('dialog').textContent).toContain('Ariel');
        expect(screen.getByRole('dialog').textContent).not.toContain('Cleaner');
    });

    it('f027 AS3-2 alone in the price list leaves nothing to sell', () => {
        counter(CLEANER);
        expect(screen.getByText(/No items to sell yet/)).toBeTruthy();
    });
});
