import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { FormEvent, ReactNode } from 'react';
import {
    afterEach,
    beforeAll,
    beforeEach,
    describe,
    expect,
    it,
    vi,
} from 'vitest';
import SaleForm from '@/components/SaleForm';
import { startingAsks } from '@/lib/asks';
import Catalogue from '@/pages/Catalogue';
import type { CatalogueItem, CounterItem, PackagePart } from '@/types';
import { inShop, item, wideWindow } from './setupPages';

// A choice in a package (018 US3): set up in the item's form, and picked at the owner's Counter.
// Inertia's `<Form>` and `useForm` are stood in for by ones that keep what was sent.

const wire = vi.hoisted(() => ({
    sent: [] as Record<string, unknown>[],
    errors: {} as Record<string, string>,
}));

vi.mock('@inertiajs/react', async () => {
    const { useRef, useState } = await import('react');
    const { inertia } = await import('./setupPages');

    return {
        ...inertia,
        Form: ({
            children,
            transform = (data) => data,
            onError,
        }: {
            children: (state: object) => ReactNode;
            transform?: (data: object) => object;
            onError?: (errors: object) => void;
        }) => {
            const [errors, setErrors] = useState({});
            const send = (e: FormEvent<HTMLFormElement>) => {
                e.preventDefault();
                const typed = Object.fromEntries(new FormData(e.currentTarget));
                wire.sent.push({ ...transform(typed) });
                setErrors(wire.errors);
                onError?.(wire.errors);
            };

            return (
                <form onSubmit={send}>
                    {children({ errors, processing: false })}
                </form>
            );
        },
        useForm: <T extends Record<string, unknown>>(initial: T) => {
            const [data, setAll] = useState(initial);
            const transform = useRef((d: T) => d as Record<string, unknown>);

            return {
                data,
                errors: wire.errors,
                processing: false,
                setData: (key: keyof T, value: unknown) =>
                    setAll((d) => ({ ...d, [key]: value })),
                transform: (fn: (d: T) => Record<string, unknown>) => {
                    transform.current = fn;
                },
                post: () => wire.sent.push(transform.current(data)),
                reset: () => setAll(initial),
            };
        },
    };
});

beforeAll(() => {
    // Radix Select asks for these, which jsdom lacks.
    Element.prototype.hasPointerCapture ??= () => false;
    Element.prototype.releasePointerCapture ??= () => {};
    Element.prototype.scrollIntoView ??= () => {};
});

beforeEach(() => {
    wire.sent.length = 0;
    wire.errors = {};
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const one = (id: string, quantity = 1): PackagePart => ({
    name: null,
    quantity,
    items: [id],
    usual: id,
});
const DETERGENT: PackagePart = {
    name: 'Detergent',
    quantity: 1,
    items: ['ariel', 'surf', 'tide'],
    usual: 'ariel',
};
const FABCON: PackagePart = {
    name: 'Fabcon',
    quantity: 1,
    items: ['del', 'downy'],
    usual: 'downy',
};

const money = (pesos: number) => ({
    minor: pesos * 100,
    text: `₱${pesos}.00`,
});
/** The text with plain spaces. */
const text = (el: Element) => (el.textContent ?? '').replaceAll(/\s+/g, ' ');
const press = (name: string) =>
    fireEvent.click(screen.getByRole('button', { name }));
/** Opens a list and picks the option that starts with `name`. */
const choose = (list: Element, name: string) => {
    fireEvent.click(list);
    fireEvent.click(
        screen.getByRole('option', { name: new RegExp(`^${name}`) }),
    );
};
const offered = (list: Element) => {
    fireEvent.click(list);
    const options = screen.getAllByRole('option').map(text);
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });

    return options;
};

describe('a choice in the form of a package', () => {
    const priced = (
        id: string,
        kind: CatalogueItem['kind'],
        name: string,
        pesos: number,
        more: Partial<CatalogueItem> = {},
    ) => item({ id, kind, name, price: money(pesos), ...more });
    const ITEMS = [
        priced('ariel', 'product', 'Ariel', 20),
        priced('del', 'product', 'Del', 9),
        priced('downy', 'product', 'Downy', 10),
        priced('dry', 'dryer', 'Dry', 60),
        priced('folding', 'service', 'Folding', 40),
        priced('perla', 'product', 'Perla', 15, { active: false }),
        priced('surf', 'product', 'Surf', 22),
        priced('tide', 'product', 'Tide', 25),
        priced('wash', 'washer', 'Wash', 60),
    ];

    const prices = (parts: PackagePart[] = [], pesos = 140, others = ITEMS) =>
        render(
            <Catalogue
                queues={[]}
                families={[]}
                items={[
                    ...others,
                    priced('full', 'package', 'Full', pesos, {
                        icon: 'package',
                        colour: 7,
                        parts,
                    }),
                ]}
                kinds={['package', 'washer', 'dryer', 'service', 'product']}
                pictures={{
                    icons: {
                        service: [{ icon: 'stars', name: 'Stars' }],
                        product: [{ icon: 'sachet', name: 'Sachet' }],
                    },
                    colours: [{ colour: 4, name: 'Lime' }],
                }}
                suggested_colour={4}
            />,
        );
    const addChoice = () => {
        prices();
        press('Add item');
        press('Add a choice');
    };
    const edit = (parts: PackagePart[], pesos?: number) => {
        prices(parts, pesos);
        press('Edit Full');
    };
    const field = (name: string) =>
        screen.getByRole<HTMLInputElement>('textbox', { name });
    const type = (name: string, value: string) =>
        fireEvent.change(field(name), { target: { value } });
    const products = () =>
        screen.getByRole('button', { name: 'Items to pick from' });
    const usual = () => screen.getByRole('combobox', { name: 'The usual one' });
    const tick = (...names: string[]) => {
        fireEvent.click(products());

        for (const name of names) {
            fireEvent.click(
                screen.getByRole('checkbox', { name: new RegExp(`^${name}`) }),
            );
        }

        fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
    };

    it('f018 AS3-1 has a name, how many, its products and the usual one', () => {
        addChoice();
        expect(document.activeElement).toBe(field('Name of the choice'));
        expect(text(products())).toBe('Tick two or more');

        type('Name of the choice', 'Detergent');
        type('How many of Detergent', '2');
        tick('Ariel', 'Surf', 'Tide');
        expect(text(products())).toBe('Ariel, Surf, Tide');
        choose(usual(), 'Surf');
        press('Add the item');

        expect(wire.sent[0].parts).toEqual([
            { ...DETERGENT, quantity: 2, usual: 'surf' },
        ]);
    });

    it('f018 AS3-1 the first one ticked is the usual one until another is chosen', () => {
        addChoice();
        tick('Tide');
        tick('Ariel', 'Surf');
        expect(text(usual())).toBe('Tide');
        expect(offered(usual())).toEqual(['Ariel', 'Surf', 'Tide']);

        choose(usual(), 'Surf');
        tick('Ariel');
        expect(text(usual())).toBe('Surf');
        tick('Surf');
        expect(text(usual())).toBe('Tide');
    });

    it('f018 AS3-1 f024 AS4-1 offers the products and services on sale, one that is a fixed part too', () => {
        edit([one('ariel'), { ...DETERGENT, items: [], usual: null }]);
        fireEvent.click(products());

        expect(screen.getAllByRole('checkbox')).toHaveLength(6);
        const said = screen
            .getByRole('dialog', { name: 'Items to pick from' })
            .querySelectorAll('label');
        expect([...said].map(text)).toEqual([
            'Folding ₱40.00',
            'Ariel ₱20.00',
            'Del ₱9.00',
            'Downy ₱10.00',
            'Surf ₱22.00',
            'Tide ₱25.00',
        ]);
    });

    it('f025 AS5-1 offers the variants of an item, each with its price, and never the item', () => {
        const spray = (size: string, pesos: number, active = true) =>
            priced(size, 'product', `Linen Spray, ${size}`, pesos, { active });
        prices([], 140, [
            spray('100 ml', 120),
            spray('200 ml', 200),
            spray('300 ml', 260, false),
        ]);
        press('Add item');
        press('Add an item');
        expect(
            offered(screen.getByRole('combobox', { name: 'Item 1' })),
        ).toEqual([
            'Linen Spray, 100 ml · ₱120.00',
            'Linen Spray, 200 ml · ₱200.00',
        ]);
        press('Add a choice');
        type('Name of the choice', 'Spray');
        fireEvent.click(products());
        expect(
            screen
                .getAllByRole('checkbox')
                .map((box) => text(box.parentElement!)),
        ).toEqual([
            'Linen Spray, 100 ml ₱120.00',
            'Linen Spray, 200 ml ₱200.00',
        ]);
        fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
        tick('Linen Spray, 100 ml', 'Linen Spray, 200 ml');
        press('Add the item');

        expect(wire.sent[0].parts).toEqual([
            one('100 ml'),
            {
                name: 'Spray',
                quantity: 1,
                items: ['100 ml', '200 ml'],
                usual: '100 ml',
            },
        ]);
    });

    it('f024 AS4-1 can be of services, one of them the usual one', () => {
        prices([], 140, [
            priced('repel', 'service', 'Water Repellent', 90, {
                sold: 'choice',
            }),
            priced('scent', 'service', 'Deodorizing', 80, { sold: 'alone' }),
            priced('rush', 'service', 'Rush Service', 150, { sold: 'add_on' }),
        ]);
        press('Add item');
        press('Add a choice');
        type('Name of the choice', 'Finish');
        fireEvent.click(products());
        expect(screen.queryByRole('checkbox', { name: /^Rush/ })).toBeNull();
        fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
        tick('Water Repellent', 'Deodorizing');
        choose(usual(), 'Deodorizing');
        press('Add the item');

        expect(wire.sent[0].parts).toEqual([
            {
                name: 'Finish',
                quantity: 1,
                items: ['repel', 'scent'],
                usual: 'scent',
            },
        ]);
    });

    it('f024 AS4-1 needs two that can be picked, and add-ons do not count', () => {
        prices([], 140, [
            priced('folding', 'service', 'Folding', 40),
            priced('rush', 'service', 'Rush Service', 150, { sold: 'add_on' }),
        ]);
        press('Add item');
        expect(
            screen.getByRole<HTMLButtonElement>('button', {
                name: 'Add a choice',
            }).disabled,
        ).toBe(true);
    });

    it('f018 AS3-1 is edited as it was saved', () => {
        edit([one('wash'), DETERGENT]);
        expect(field('Name of the choice').value).toBe('Detergent');
        expect(text(products())).toBe('Ariel, Surf, Tide');
        expect(text(usual())).toBe('Ariel');
        press('Save');

        expect(wire.sent[0].parts).toEqual([one('wash'), DETERGENT]);
    });

    it('f018 AS3-1 says at each field why it was refused', () => {
        edit([one('wash'), DETERGENT, { ...FABCON, name: '' }]);
        wire.errors = {
            'parts.1': 'A choice needs two different items or more.',
            'parts.1.quantity': 'Use a number from 1 to 99.',
            'parts.2': 'Pick one item, or name the choice.',
        };
        press('Save');

        const [detergent, fabcon] = screen
            .getAllByRole('group', { name: /^Choice/ })
            .map((group) => within(group));
        const said = (el: HTMLElement) =>
            el.getAttribute('aria-invalid') === 'true' &&
            document.getElementById(
                el.getAttribute('aria-describedby')!.split(' ')[0],
            )?.textContent;
        const button = { name: 'Items to pick from' };
        const named = { name: 'Name of the choice' };
        expect(said(detergent.getByRole('button', button))).toBe(
            'A choice needs two different items or more.',
        );
        expect(
            said(
                detergent.getByRole('textbox', {
                    name: 'How many of Detergent',
                }),
            ),
        ).toBe('Use a number from 1 to 99.');
        expect(said(detergent.getByRole('textbox', named))).toBe(false);
        expect(said(fabcon.getByRole('textbox', named))).toBe(
            'Pick one item, or name the choice.',
        );
        type('How many of Detergent', '1');
        fireEvent.change(fabcon.getByRole('textbox', named), {
            target: { value: 'Fabcon' },
        });
        expect(said(fabcon.getByRole('button', button))).toBe(false);
    });

    it('f018 AS3-1 without a product or a name is sent so that the server refuses it', () => {
        const sent = { name: 'Detergent', quantity: 1, items: [] };
        addChoice();
        type('Name of the choice', 'Detergent');
        press('Add the item');
        expect(wire.sent[0].parts).toEqual([{ ...sent, usual: null }]);

        // With its one product as the usual one it would be stored as a fixed part.
        type('Name of the choice', ' ');
        tick('Ariel');
        press('Add the item');
        expect(wire.sent[1].parts).toEqual([
            { ...sent, name: ' ', items: ['ariel'], usual: null },
        ]);
    });

    it('f018 AS3-1 is not thrown away without a question', () => {
        edit([one('wash'), DETERGENT], 100);
        type('Name of the choice', 'Soap');
        fireEvent.keyDown(document.activeElement!, { key: 'Escape' });

        expect(
            screen.getByRole('alertdialog', {
                name: 'Throw away your changes?',
            }),
        ).toBeTruthy();
    });

    it('the focus goes from a removed choice to the button that adds one', () => {
        addChoice();
        press('Remove this choice');

        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Add a choice' }),
        );
    });

    it('the focus goes to the other button when no choice can be added', () => {
        const retired = ITEMS.map((i) =>
            i.kind === 'product' ? { ...i, active: false } : i,
        );
        prices([one('wash'), DETERGENT], 140, retired);
        press('Edit Full');
        press('Remove Detergent');

        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Add an item' }),
        );
    });

    it('f018 AS3-2 the price counts the usual product', () => {
        edit([one('wash'), one('dry'), DETERGENT]);
        expect(field('Price').value).toBe('140.00');
        choose(usual(), 'Tide');
        expect(field('Price').value).toBe('145.00');
        type('How many of Detergent', '2');
        expect(field('Price').value).toBe('170.00');
    });
});

describe('a choice at the Counter', () => {
    const sold = (
        id: string,
        kind: CounterItem['kind'],
        name: string,
        pesos: number,
        more: Partial<CounterItem> = {},
    ): CounterItem => ({
        id,
        kind,
        name,
        price: money(pesos),
        ...startingAsks(kind),
        tracked: false,
        icon: null,
        colour: null,
        unit: null,
        on_hand: null,
        low: null,
        ...more,
    });
    const product = (id: string, name: string, on_hand: number) =>
        sold(id, 'product', name, 20, { unit: 'sachet', on_hand, low: false });
    const FULL = sold('full', 'package', 'Full', 180, {
        icon: 'package',
        colour: 7,
        parts: [one('wash', 2), DETERGENT, one('dry'), FABCON],
    });
    const form = (full = FULL) => (
        <SaleForm
            shopId="shop-1"
            shiftId="s1"
            items={[
                full,
                sold('wash', 'washer', 'Wash', 60),
                sold('dry', 'dryer', 'Dry', 60),
                product('ariel', 'Ariel', 34),
                product('del', 'Del', 5),
                product('downy', 'Downy', 21),
                product('surf', 'Surf', 12),
                product('tide', 'Tide', 0),
            ]}
            currency="PHP"
            methods={[]}
            names={[]}
            photoLimit={{ bytes: 10, message: 'Too large.' }}
            submitKey="k1"
        />
    );
    const tap = () =>
        fireEvent.click(
            within(screen.getByRole('region', { name: 'Items' })).getByRole(
                'button',
                { name: /^Full/ },
            ),
        );
    const lines = () =>
        within(screen.getByRole('list', { name: 'This sale' })).getAllByRole(
            'listitem',
        );
    const select = (choice: string, line = 0) =>
        within(lines()[line]).getByRole('button', {
            name: new RegExp(`^(${choice}: |Choose ${choice.toLowerCase()}$)`),
        });
    /** Opens a choice and taps the tile that starts with `name`. */
    const choose = (choice: Element, name: string) => {
        fireEvent.click(choice);
        fireEvent.click(
            screen.getByRole('radio', { name: new RegExp(`^${name}`) }),
        );
    };
    const offered = (choice: Element) => {
        fireEvent.click(choice);
        const tiles = screen.getAllByRole('radio').map(text);
        fireEvent.keyDown(document.activeElement!, { key: 'Escape' });

        return tiles;
    };
    const quantity = (line = 0) =>
        within(lines()[line]).getByRole<HTMLInputElement>('textbox', {
            name: 'Quantity',
        }).value;
    const record = () =>
        screen.getByRole<HTMLButtonElement>('button', { name: 'Record sale' });
    const sentItems = () => {
        fireEvent.click(record());
        const { lines } = wire.sent.at(-1) as {
            lines: { quantity: number; parts: { item_id: string }[] }[];
        };

        return lines.map((l) => [l.quantity, ...l.parts.map((p) => p.item_id)]);
    };

    it('f018 AS3-3 has the usual product picked, beside the fixed parts as text', () => {
        render(form());
        tap();
        expect(within(lines()[0]).getByText(/Wash, Dry$/)).toBeTruthy();
        expect(text(select('Detergent'))).toBe('DetergentAriel');
        expect(text(select('Fabcon'))).toBe('FabconDowny');
        expect(sentItems()).toEqual([[1, 'wash', 'ariel', 'dry', 'downy']]);
    });

    it('f018 AS3-4 a pick changes the whole line and not its price', () => {
        render(form());
        tap();
        tap();
        expect(offered(select('Detergent'))).toEqual([
            'Ariel34 on hand',
            'Surf12 on hand',
            'TideNone on hand',
        ]);
        choose(select('Detergent'), 'Surf');

        expect(lines()).toHaveLength(1);
        expect(text(lines()[0])).toContain('Full₱360.00');
        expect(text(select('Detergent'))).toBe('DetergentSurf');
        expect(sentItems()).toEqual([[2, 'wash', 'surf', 'dry', 'downy']]);
    });

    it('f018 AS3-6 tap, pick, tap gives two lines, and the same picks make one', () => {
        render(form());
        tap();
        choose(select('Detergent'), 'Surf');
        tap();
        tap();
        expect(lines()).toHaveLength(2);
        expect([quantity(0), quantity(1)]).toEqual(['1', '2']);

        const changed = select('Detergent', 1);
        choose(changed, 'Surf');
        expect(lines()).toHaveLength(1);
        expect(quantity()).toBe('3');
        // The one that was changed stays, and the focus with it.
        expect(select('Detergent')).toBe(changed);
        expect(sentItems()).toEqual([[3, 'wash', 'surf', 'dry', 'downy']]);
    });

    it('f018 AS3-7 a product with none on hand cannot be picked', () => {
        render(form());
        tap();
        fireEvent.click(select('Detergent'));
        const isOff = (name: RegExp) =>
            screen.getByRole<HTMLButtonElement>('radio', { name }).disabled;
        expect(isOff(/^Tide/)).toBe(true);
        expect(isOff(/^Surf/)).toBe(false);
    });

    it('f018 AS3-7 a choice whose usual product ran out asks for another', () => {
        render(form({ ...FULL, parts: [{ ...DETERGENT, usual: 'tide' }] }));
        tap();
        expect(text(select('Detergent'))).toBe('Choose detergent');
        expect(record().disabled).toBe(true);
        choose(select('Detergent'), 'Surf');
        expect(record().disabled).toBe(false);
    });

    it('f018 AS3-7 a package of which nothing is left cannot be added', () => {
        render(form({ ...FULL, parts: [one('wash'), one('tide')] }));
        tap();
        expect(screen.queryByLabelText('Quantity')).toBeNull();
    });

    it('f018 AS3-4 a pick that is gone leaves its button without one, and Record off until another', () => {
        const { rerender } = render(form());
        tap();
        choose(select('Detergent'), 'Surf');
        const without = { ...DETERGENT, items: ['ariel', 'tide'] };
        rerender(
            form({ ...FULL, parts: [one('wash', 2), without, one('dry')] }),
        );

        expect(text(select('Detergent'))).toBe('Choose detergent');
        expect(record().disabled).toBe(true);
        choose(select('Detergent'), 'Ariel');
        expect(record().disabled).toBe(false);
        expect(sentItems()).toEqual([[1, 'wash', 'ariel', 'dry']]);
    });

    it('f018 AS2-10 a pick stays in its own choice when another one is removed', () => {
        const extra = { ...DETERGENT, name: 'Extra' };
        const { rerender } = render(
            form({ ...FULL, parts: [one('wash'), DETERGENT, extra] }),
        );
        tap();
        choose(select('Extra'), 'Surf');
        rerender(form({ ...FULL, parts: [one('wash'), extra] }));

        expect(sentItems()).toEqual([[1, 'wash', 'surf']]);
    });
});
