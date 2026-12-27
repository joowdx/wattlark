import {
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
    within,
} from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import SaleForm from '@/components/SaleForm';
import { startingAsks } from '@/lib/asks';
import type { Family } from '@/lib/variants';
import type { CounterItem } from '@/types';

// Variants at the owner's Counter (025 US2), which work as in the app (AS2-12).

type Posted = { lines: Record<string, unknown>[] };

const state = vi.hoisted(() => ({ posted: [] as Record<string, unknown>[] }));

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
                post: () => state.posted.push(transform.current(data)),
                reset: () => setAll(initial),
            };
        },
    };
});

beforeEach(() => {
    state.posted = [];
    vi.stubGlobal(
        'ResizeObserver',
        class {
            constructor(private seen: (entries: object[]) => void) {}
            observe() {
                this.seen([{ contentRect: { width: 1000 } }]);
            }
            unobserve() {}
            disconnect() {}
        },
    );
    vi.stubGlobal('fetch', () =>
        Promise.resolve({
            ok: true,
            headers: new Headers({ ETag: `"${'a'.repeat(64)}"` }),
            arrayBuffer: () => Promise.resolve(new ArrayBuffer(3)),
        }),
    );
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const item = (
    id: string,
    kind: CounterItem['kind'],
    name: string,
    pesos: number,
    more: Partial<CounterItem> = {},
): CounterItem => ({
    id,
    kind,
    name,
    price: { minor: pesos * 100, text: `₱${pesos}.00` },
    ...startingAsks(kind),
    tracked: false,
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
    ...more,
});
/** The ids of the values are their names. */
const family = (
    id: string,
    name: string,
    options: Record<string, string[]>,
): Family => ({
    id,
    name,
    options: Object.entries(options).map(([name, values]) => ({
        id: name,
        name,
        values: values.map((value) => ({ id: value, name: value })),
    })),
});
const variant = (
    { id, name }: Family,
    kind: CounterItem['kind'],
    values: string[],
    pesos: number,
    more: Partial<CounterItem> = {},
) =>
    item([id, ...values].join(' '), kind, [name, ...values].join(', '), pesos, {
        family: id,
        values,
        ...more,
    });

const SPRAY = family('spray', 'Linen Spray', { Size: ['100 ml', '200 ml'] });
const WIRE = family('wire', 'Wire', {
    Colour: ['Red', 'Black'],
    Length: ['5 m', '10 m'],
});
const SHOES = family('shoes', 'Shoe Cleaning', {
    Type: ['Deep', 'Premium'],
    Colour: ['Colored', 'White'],
});
const offers = (type: string): Partial<CounterItem> => ({
    add_ons: [
        { id: 'water', not_for: type === 'Premium' ? ['Premium'] : [] },
        { id: 'repaint', not_for: type === 'Premium' ? ['Premium'] : [] },
        { id: 'rush', not_for: [] },
    ],
});
const ITEMS = [
    item('press', 'service', 'Ironing', 40),
    variant(SHOES, 'service', ['Deep', 'Colored'], 299, offers('Deep')),
    variant(SHOES, 'service', ['Deep', 'White'], 349, offers('Deep')),
    variant(SHOES, 'service', ['Premium', 'Colored'], 499, offers('Premium')),
    variant(SHOES, 'service', ['Premium', 'White'], 549, offers('Premium')),
    variant(SPRAY, 'product', ['100 ml'], 120, { on_hand: 8 }),
    variant(SPRAY, 'product', ['200 ml'], 200, { on_hand: 3 }),
    variant(WIRE, 'product', ['Red', '5 m'], 45, { on_hand: 10 }),
    variant(WIRE, 'product', ['Black', '5 m'], 45, { on_hand: 0 }),
    variant(WIRE, 'product', ['Black', '10 m'], 80, { on_hand: 6 }),
    item('water', 'service', 'Water Proofing', 150, {
        sold: 'add_on',
        one_only: true,
    }),
    item('repaint', 'service', 'Repaint', 500, {
        sold: 'add_on',
        one_only: true,
        asks_photo: 'required',
    }),
    item('rush', 'service', 'Rush Service', 100, {
        sold: 'add_on',
        one_only: true,
    }),
];

const counter = (items = ITEMS) =>
    render(
        <SaleForm
            shopId="shop-1"
            shiftId={null}
            items={items}
            families={[SHOES, SPRAY, WIRE]}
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
    cards().find((c) => c.querySelector('.font-bold')!.textContent === name)!;
const open = (name: string) => fireEvent.click(card(name));
const button = (name: string | RegExp) =>
    screen.getByRole<HTMLButtonElement>('button', { name });
const press = (name: string | RegExp) => fireEvent.click(button(name));
const dialog = () => within(screen.getByRole('dialog'));
/** The tiles of an option, by its name. */
const values = (option: string) =>
    within(
        dialog().getByRole('radiogroup', { name: option }),
    ).getAllByRole<HTMLButtonElement>('radio');
const says = (option: string) => values(option).map((v) => v.textContent);
const tile = (option: string, value: string) =>
    values(option).find((v) => v.textContent!.startsWith(value))!;
const tap = (option: string, value: string) =>
    fireEvent.click(tile(option, value));
const add = (name: string, picks: Record<string, string>) => {
    open(name);
    Object.entries(picks).forEach(([option, value]) => tap(option, value));
};
const lines = () => [
    // Behind an open dialog it is hidden.
    ...screen.getByRole('list', { name: 'This sale', hidden: true }).children,
];
const line = (at = 0) => within(lines()[at] as HTMLElement);
const quantity = (at = 0) =>
    line(at).getByRole<HTMLInputElement>('textbox', { name: 'Quantity' }).value;
const record = () => {
    press('Record sale');

    return (state.posted.at(-1) as Posted).lines;
};
const search = () => screen.getByRole('textbox', { name: 'Search items' });
const type = (words: string) =>
    fireEvent.change(search(), { target: { value: words } });
const found = () =>
    within(
        screen.getByRole('list', { name: 'Found' }),
    ).getAllByRole<HTMLButtonElement>('button');

describe('an item with variants at the Counter', () => {
    it('f025 AS2-1 f025 AS2-12 is there once, with its lowest and highest price', () => {
        counter();
        expect(cards().map((c) => c.textContent)).toEqual([
            'Ironing₱40.00',
            'Shoe Cleaning₱299.00 to ₱549.00',
            'Linen Spray₱120.00 to ₱200.00',
            'Wire₱45.00 to ₱80.00',
        ]);
    });

    it('f025 AS2-2 lists the variants of one option, and one tap adds one', () => {
        counter();
        open('Linen Spray');
        expect(says('Size')).toEqual([
            '100 ml₱120.008 on hand',
            '200 ml₱200.003 on hand',
        ]);
        expect(dialog().queryByRole('radio', { checked: true })).toBeNull();
        tap('Size', '200 ml');
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(card('Linen Spray').textContent).toContain('1 in this sale');
        expect(record()).toEqual([
            { item_id: 'spray 200 ml', quantity: 1, shown_minor: 20_000 },
        ]);
    });

    it('f025 AS2-3 is picked by one value of each option, in any order', () => {
        counter();
        open('Wire');
        expect(says('Colour')).toEqual(['Redfrom ₱45.00', 'Blackfrom ₱45.00']);
        expect(says('Length')).toEqual(['5 mfrom ₱45.00', '10 mfrom ₱80.00']);
        tap('Length', '10 m');
        expect(tile('Colour', 'Red').disabled).toBe(true);
        expect(says('Colour')).toEqual([
            'RedNot with 10 m',
            'Black₱80.006 on hand',
        ]);
        tap('Colour', 'Black');
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(record()).toMatchObject([
            { item_id: 'wire Black 10 m', quantity: 1 },
        ]);
    });

    it('f025 AS2-4 adds nothing when it is closed, and starts anew', () => {
        counter();
        open('Wire');
        tap('Colour', 'Black');
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(screen.queryByRole('list', { name: 'This sale' })).toBeNull();
        open('Wire');
        expect(dialog().queryByRole('radio', { checked: true })).toBeNull();
    });

    it('f025 AS2-5 has a line for each variant', () => {
        counter();
        add('Linen Spray', { Size: '100 ml' });
        add('Linen Spray', { Size: '200 ml' });
        add('Linen Spray', { Size: '100 ml' });
        expect(lines()).toHaveLength(2);
        expect(quantity(0)).toBe('2');
        fireEvent.click(line(1).getByRole('button', { name: 'One more' }));
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(quantity(1)).toBe('2');
        expect(card('Linen Spray').textContent).toContain('4 in this sale');
    });

    it('f025 AS2-9 has a variant with none on hand, or with all in the sale, off with the reason', () => {
        counter();
        open('Wire');
        tap('Colour', 'Black');
        expect(tile('Length', '5 m').disabled).toBe(true);
        expect(tile('Length', '5 m').textContent).toContain('None on hand');
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
        [1, 2, 3].forEach(() => add('Linen Spray', { Size: '200 ml' }));
        open('Linen Spray');
        expect(tile('Size', '200 ml').disabled).toBe(true);
        expect(tile('Size', '200 ml').textContent).toContain('Only 3 on hand');
    });

    it('f025 AS2-13 a service has the price of each variant and no units', () => {
        counter();
        open('Shoe Cleaning');
        tap('Type', 'Deep');
        expect(says('Colour')).toEqual(['Colored₱299.00', 'White₱349.00']);
        tap('Colour', 'White');
        expect(record()).toMatchObject([
            { item_id: 'shoes Deep White', shown_minor: 34_900 },
        ]);
    });
});

describe('another variant for a line', () => {
    it('f025 AS2-6 is picked from its values, and the quantity stays', () => {
        counter();
        add('Linen Spray', { Size: '100 ml' });
        press('One more');
        expect(line().getByText('Linen Spray')).toBeTruthy();
        press('Linen Spray, 100 ml, change');
        expect(dialog().getByRole('radio', { checked: true }).textContent).toBe(
            '100 ml₱120.006 on hand',
        );
        tap('Size', '200 ml');
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(button('Linen Spray, 200 ml, change').textContent).toBe(
            '200 ml',
        );
        expect(record()).toEqual([
            { item_id: 'spray 200 ml', quantity: 2, shown_minor: 20_000 },
        ]);
    });

    it('f025 AS2-6 is not one with too few on hand for the line', () => {
        counter();
        add('Linen Spray', { Size: '100 ml' });
        [2, 3, 4].forEach(() => press('One more'));
        press('Linen Spray, 100 ml, change');
        expect(tile('Size', '200 ml').disabled).toBe(true);
        expect(tile('Size', '200 ml').textContent).toContain('Only 3 on hand');
    });

    it('f025 AS2-6 with more options waits for Done, and joins the line that is like it', () => {
        counter();
        add('Shoe Cleaning', { Type: 'Deep', Colour: 'White' });
        add('Shoe Cleaning', { Type: 'Premium', Colour: 'Colored' });
        press('Shoe Cleaning, Premium, Colored, change');
        tap('Type', 'Deep');
        tap('Colour', 'White');
        expect(dialog().getByText('Price').parentElement!.textContent).toBe(
            'Price₱349.00',
        );
        expect(lines()).toHaveLength(2);
        press('Done');
        expect(lines()).toHaveLength(1);
        expect(quantity()).toBe('2');
    });

    it('f025 AS2-6 a second tap lets go of a value, for one that does not go with it', () => {
        counter();
        add('Wire', { Colour: 'Red', Length: '5 m' });
        press('Wire, Red, 5 m, change');
        expect(tile('Length', '10 m').disabled).toBe(true);
        tap('Colour', 'Red');
        expect(
            dialog().getByRole<HTMLButtonElement>('button', { name: 'Done' })
                .disabled,
        ).toBe(true);
        tap('Length', '10 m');
        tap('Colour', 'Black');
        press('Done');
        expect(record()).toMatchObject([
            { item_id: 'wire Black 10 m', quantity: 1 },
        ]);
    });

    const withAddOns = (...names: string[]) => {
        counter();
        add('Shoe Cleaning', { Type: 'Deep', Colour: 'White' });
        press('Add-ons of Shoe Cleaning, Deep, White');
        names.forEach((name) =>
            fireEvent.click(
                dialog().getByRole('button', {
                    name: new RegExp(`^${name}`),
                }),
            ),
        );
        press('Done');
    };
    const toPremium = () => {
        press('Shoe Cleaning, Deep, White, change');
        tap('Type', 'Premium');
        press('Done');
    };

    it('f025 AS2-6 f024 AS2-19 names the add-on that comes off first', () => {
        withAddOns('Water Proofing', 'Rush Service');
        toPremium();
        const question = () => within(screen.getByRole('alertdialog'));
        expect(
            question().getByText(
                'Water Proofing is not offered with Premium and comes off.',
            ),
        ).toBeTruthy();
        fireEvent.click(question().getByRole('button', { name: 'Keep' }));
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
        expect(record()[0]).toMatchObject({ item_id: 'shoes Deep White' });
        expect(record()[0].add_ons).toHaveLength(2);

        toPremium();
        fireEvent.click(question().getByRole('button', { name: 'Go on' }));
        expect(record()[0]).toMatchObject({
            item_id: 'shoes Premium White',
            add_ons: [{ item_id: 'rush' }],
        });

        // It came off, so it is not back with the first variant.
        press('Shoe Cleaning, Premium, White, change');
        tap('Type', 'Deep');
        press('Done');
        expect(screen.queryByRole('alertdialog')).toBeNull();
        expect(record()[0].add_ons).toHaveLength(1);
    });

    it('f024 AS2-19 says that the photo for such an add-on goes too', async () => {
        withAddOns('Repaint');
        const name = 'Shoe Cleaning, Deep, White';
        fireEvent.change(
            document.querySelector(`input[aria-label="Photo of ${name}"]`)!,
            { target: { files: [new File(['x'], 'a.jpg')] } },
        );
        await waitFor(() =>
            expect(button(`Look at photo 1 of ${name}`)).toBeTruthy(),
        );
        toPremium();
        expect(screen.getByRole('alertdialog').textContent).toContain(
            `Repaint is not offered with Premium and comes off. The photo of ${name} will be erased.`,
        );
        press('Go on');
        expect(screen.queryByRole('button', { name: /^Look at/ })).toBeNull();
    });

    it('f024 AS2-18 an add-on that it cannot have is the last, off with the reason', () => {
        counter();
        add('Shoe Cleaning', { Type: 'Premium', Colour: 'White' });
        press('Add-ons of Shoe Cleaning, Premium, White');
        const tiles = within(
            dialog().getByRole('toolbar', { name: 'Add-ons' }),
        ).getAllByRole<HTMLButtonElement>('button');
        expect(tiles.map((t) => t.textContent)).toEqual([
            'Rush Service₱100.00',
            'Water Proofing₱150.00Not with Premium',
            'Repaint₱500.00Not with Premium',
        ]);
        expect(tiles.map((t) => t.disabled)).toEqual([false, true, true]);
    });
});

describe('the search at the Counter', () => {
    it('f025 AS2-7 finds the variants with a value, and one tap adds one', () => {
        counter();
        type('200 ml');
        expect(screen.queryByRole('region', { name: 'Items' })).toBeNull();
        expect(found().map((f) => f.textContent)).toEqual([
            'Linen Spray, 200 ml3 on hand₱200.00',
        ]);
        fireEvent.click(found()[0]);
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(found()[0].textContent).toContain('1 in this sale');
        expect(record()).toMatchObject([{ item_id: 'spray 200 ml' }]);
    });

    it('f025 AS2-7 has none that is only an add-on, and says when it finds nothing', () => {
        counter();
        type('rush');
        expect(screen.getByText('Nothing found for “rush”.')).toBeTruthy();
    });

    it('f025 AS2-7 is reached with / and emptied with Escape or its button', () => {
        counter();
        fireEvent.keyDown(document.body, { key: '/' });
        expect(document.activeElement).toBe(search());
        type('wire');
        fireEvent.keyDown(search(), { key: 'Escape' });
        expect(cards()).toHaveLength(4);
        type('wire');
        press('Clear the search');
        expect(cards()).toHaveLength(4);
        expect(document.activeElement).toBe(search());
    });

    it('f025 AS2-7 does not record the sale with Enter', () => {
        counter();
        open('Ironing');
        type('wire');
        expect(fireEvent.keyDown(search(), { key: 'Enter' })).toBe(false);
    });

    const packageOf = (...items: string[]) =>
        item('set', 'package', 'Care set', 180, {
            icon: 'package',
            colour: 7,
            parts: [{ name: 'Spray', quantity: 1, items, usual: items[0] }],
        });

    it('f025 AS5-2 names the picks of one item by their variant, at the price of the package', () => {
        counter([...ITEMS, packageOf('spray 100 ml', 'spray 200 ml')]);
        open('Care set');
        press('Spray: 100 ml, change');
        expect(
            dialog()
                .getAllByRole('radio')
                .map((r) => r.textContent),
        ).toEqual(['100 ml8 on hand', '200 ml3 on hand']);
        fireEvent.click(dialog().getByRole('radio', { name: /^200 ml/ }));

        expect(button('Spray: 200 ml, change')).toBeTruthy();
        expect(lines()[0].textContent).toContain('₱180.00');
        expect(record()[0]).toMatchObject({
            item_id: 'set',
            parts: [{ item_id: 'spray 200 ml' }],
        });
    });

    it('f025 AS5-2 names picks of different items in full', () => {
        counter([...ITEMS, packageOf('spray 100 ml', 'wire Red 5 m')]);
        open('Care set');
        expect(button('Spray: Linen Spray, 100 ml, change')).toBeTruthy();
    });
});
