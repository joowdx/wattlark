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
import type { CounterItem, PackagePart } from '@/types';

// Add-ons at the owner's Counter (024 US2, US7).

type Posted = { lines: Record<string, unknown>[] };

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    posted: [] as Record<string, unknown>[],
}));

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
                errors: state.errors,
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
    state.errors = {};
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
const only = { sold: 'add_on', one_only: true } as const;
const RUSH = item('rush', 'service', 'Rush Service', 150, only);
const REPAINT = item('repaint', 'service', 'Repaint', 500, {
    ...only,
    asks_photo: 'required',
});
const offered = (...ids: string[]) => ids.map((id) => ({ id, not_for: [] }));
const LACES = item('laces', 'product', 'Laces', 50, { on_hand: 5 });
const GLOVE = item('glove', 'service', 'Glove cleaning', 90, {
    sold: 'choice',
});
const PHOTO = item('photo', 'service', 'Leather care', 90, {
    asks_photo: 'optional',
});
const DEEP = item('deep', 'service', 'Deep Cleaning', 350, {
    sold: 'alone',
    add_ons: offered('rush', 'repaint', 'laces'),
});
const part = (items: string[], name: string | null = null): PackagePart => ({
    name,
    quantity: 1,
    items,
    usual: items[0],
});
const CARE = item('care', 'package', 'Shoe Care', 700, {
    parts: [part(['deep']), part(['photo', 'glove'], 'Extra')],
    add_ons: offered('repaint'),
});
const PRESS = item('press', 'service', 'Ironing', 40);

const counter = () =>
    render(
        <SaleForm
            shopId="shop-1"
            shiftId={null}
            items={[DEEP, CARE, PRESS, RUSH, REPAINT, LACES, GLOVE, PHOTO]}
            currency="PHP"
            methods={[]}
            names={[]}
            photoLimit={{ bytes: 1000, message: '' }}
            submitKey="k1"
        />,
    );
const cards = () =>
    within(screen.getByRole('region', { name: 'Items' })).getAllByRole(
        'button',
    );
const add = (name: string, times = 1) => {
    for (let i = 0; i < times; i += 1) {
        fireEvent.click(cards().find((c) => c.textContent?.startsWith(name))!);
    }
};
const line = (at = 0) =>
    within(
        screen.getByRole('list', { name: 'This sale' }).children[
            at
        ] as HTMLElement,
    );
const button = (name: string | RegExp) =>
    screen.getByRole<HTMLButtonElement>('button', { name });
const press = (name: string | RegExp) => fireEvent.click(button(name));
const dialog = () => within(screen.getByRole('dialog'));
const tiles = () =>
    within(dialog().getByRole('toolbar', { name: 'Add-ons' }))
        .getAllByRole<HTMLButtonElement>('button')
        .filter((b) => !b.ariaLabel);
const tile = (name: string) =>
    tiles().find((t) => t.textContent?.includes(name))!;
const tap = (name: string) => fireEvent.click(tile(name));
const isOn = (name: string) =>
    tile(name).getAttribute('aria-pressed') === 'true';
const forWhich = (name: string) =>
    fireEvent.click(dialog().getByRole('radio', { name }));
const done = () => press('Done');
const total = () =>
    screen
        .getAllByRole('status')
        .find((s) => s.textContent?.startsWith('Total'))!.textContent;
const record = () => {
    press('Record sale');

    return (state.posted.at(-1) as Posted).lines;
};
/** The rows of the single items in a line, by what they say. */
const rows = (at = 0) =>
    line(at)
        .getAllByRole('listitem')
        .map((li) => li.textContent);
const photo = async (name: string) => {
    fireEvent.change(
        document.querySelector(`input[aria-label="Photo of ${name}"]`)!,
        { target: { files: [new File(['x'], 'a.jpg')] } },
    );
    await waitFor(() =>
        expect(button(`Look at photo 1 of ${name}`)).toBeTruthy(),
    );
};

describe('add-ons at the Counter', () => {
    it('f024 AS2-13 f024 AS3-2 are not among the items to sell, nor what is only a choice', () => {
        counter();
        expect(
            cards().map((c) => c.querySelector('.font-bold')!.textContent),
        ).toEqual([
            'Deep Cleaning',
            'Shoe Care',
            'Ironing',
            'Laces',
            'Leather care',
        ]);
    });

    it('f024 AS2-1 an item is added at once with none, and its row shows that there are some', () => {
        counter();
        add('Deep Cleaning');
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(button('Add-ons of Deep Cleaning').textContent).toBe('Add-ons');
        expect(record()).toEqual([
            { item_id: 'deep', quantity: 1, shown_minor: 35_000 },
        ]);
        add('Ironing');
        expect(line(1).queryByRole('button', { name: /Add-ons/ })).toBeNull();
    });

    it('f024 AS2-2 all are shown with their prices, and stay open until Done', () => {
        counter();
        add('Deep Cleaning');
        press('Add-ons of Deep Cleaning');
        expect(dialog().getByText('Deep Cleaning')).toBeTruthy();
        expect(tiles().map((t) => t.textContent)).toEqual([
            'Rush Service₱150.00',
            'Repaint₱500.00',
            'Laces₱50.005 on hand',
        ]);
        tap('Rush Service');
        tap('Laces');
        expect(isOn('Rush Service')).toBe(true);
        expect(isOn('Laces')).toBe(true);
        done();
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('f024 AS2-3 One only is off with a second tap, any other has one less and one more', () => {
        counter();
        add('Deep Cleaning');
        press('Add-ons of Deep Cleaning');
        tap('Rush Service');
        expect(dialog().queryByRole('button', { name: /^One/ })).toBeNull();
        tap('Rush Service');
        expect(isOn('Rush Service')).toBe(false);
        tap('Laces');
        tap('Laces');
        expect(tile('Laces').textContent).toMatch(/^1 taken/);
        const more = () =>
            dialog().getByRole<HTMLButtonElement>('button', {
                name: 'One more Laces',
            });
        [2, 3, 4, 5].forEach(() => fireEvent.click(more()));
        expect(tile('Laces').textContent).toMatch(/^5 taken/);
        expect(more().disabled).toBe(true);
        [4, 3, 2, 1, 0].forEach(() =>
            fireEvent.click(
                dialog().getByRole('button', { name: 'One less Laces' }),
            ),
        );
        expect(isOn('Laces')).toBe(false);
    });

    it('f024 AS2-4 f024 AS7-8 are under their single item with a small picture, how many and the amount', () => {
        counter();
        add('Deep Cleaning');
        press('Add-ons of Deep Cleaning');
        tap('Rush Service');
        tap('Laces');
        fireEvent.click(dialog().getByRole('button', { name: /^One more/ }));
        done();
        const taken = within(
            line().getByRole('list', { name: 'Add-ons of Deep Cleaning' }),
        ).getAllByRole('listitem');
        const said = taken.at(0)!.querySelectorAll('p');
        expect([...said].map((p) => p.textContent)).toEqual([
            'Rush Service₱150.00',
            '2\u00a0×\u00a0Laces₱100.00',
        ]);

        for (const p of said) {
            expect(p.querySelector('[data-picture]')).toBeTruthy();
        }

        expect(total()).toBe('Total₱600.00');
        expect(record()[0].add_ons).toMatchObject([
            { piece: 1, item_id: 'rush', quantity: 1, shown_minor: 15_000 },
            { piece: 1, item_id: 'laces', quantity: 2, shown_minor: 5_000 },
        ]);
    });

    it('f024 AS2-5 are of the one they were taken for', () => {
        counter();
        add('Deep Cleaning', 2);
        press('Add-ons of Deep Cleaning 2');
        tap('Rush Service');
        done();
        expect(rows()).toEqual(['1Add-ons', '2Rush Service₱150.00Add-ons']);
        expect(record()[0].add_ons).toMatchObject([{ piece: 2 }]);
    });

    it('f024 AS2-6 go with the single item, and Undo brings both back', () => {
        counter();
        add('Deep Cleaning', 2);
        press('Add-ons of Deep Cleaning 1');
        tap('Rush Service');
        done();
        press('Remove Deep Cleaning 1');
        expect(total()).toBe('Total₱350.00');
        expect(screen.getByText('Deep Cleaning 1 removed')).toBeTruthy();
        press('Undo');
        expect(total()).toBe('Total₱850.00');
        expect(rows()[0]).toContain('Rush Service');
    });

    it('f024 AS2-6 also when it is the only one', () => {
        counter();
        add('Deep Cleaning');
        press('Add-ons of Deep Cleaning');
        tap('Rush Service');
        done();
        add('Ironing');
        press('Remove Deep Cleaning');
        expect(total()).toBe('Total₱40.00');
        expect(screen.getByText('Deep Cleaning removed')).toBeTruthy();
        press('Undo');
        expect(total()).toBe('Total₱540.00');
        expect(rows()[0]).toContain('Rush Service');
        expect(screen.queryByText(/removed/)).toBeNull();
    });

    it('f024 AS2-15 f024 AS2-17 open at the tapped one, and All gives it to the others', () => {
        counter();
        add('Deep Cleaning', 3);
        press('Add-ons of Deep Cleaning 2');
        const which = within(
            dialog().getByRole('radiogroup', { name: 'For which one' }),
        );
        expect(which.getAllByRole('radio').map((r) => r.textContent)).toEqual([
            'All 3',
            '1',
            '2',
            '3',
        ]);
        expect(which.getByRole('radio', { checked: true }).ariaLabel).toBe(
            'Deep Cleaning 2',
        );
        tap('Rush Service');
        forWhich('All 3');
        expect(isOn('Rush Service')).toBe(false);
        expect(tile('Rush Service').textContent).toContain('1 of 3');
        tap('Rush Service');
        expect(isOn('Rush Service')).toBe(true);
        forWhich('Deep Cleaning 1');
        expect(isOn('Rush Service')).toBe(true);
        forWhich('All 3');
        tap('Rush Service');
        expect(tile('Rush Service').textContent).toBe('Rush Service₱150.00');
    });

    it('f024 AS2-16 says how many are on hand when there are too few for all', () => {
        counter();
        add('Deep Cleaning', 6);
        press('Add-ons of Deep Cleaning 1');
        expect(tile('Laces').disabled).toBe(false);
        forWhich('All 6');
        expect(tile('Laces').disabled).toBe(true);
        expect(tile('Laces').textContent).toBe('Laces₱50.00Only 5 on hand');
    });

    it('f024 AS7-7 what they cost and Done stay in sight', () => {
        counter();
        add('Deep Cleaning', 2);
        press('Add-ons of Deep Cleaning 1');
        forWhich('All 2');
        tap('Rush Service');
        expect(dialog().getByText('Add-ons for all 2')).toBeTruthy();
        const cost = dialog().getByText('₱300.00');
        const scrolls = tiles()[0].closest('.overflow-auto')!;
        expect(scrolls.contains(cost)).toBe(false);
        expect(scrolls.contains(button('Done'))).toBe(false);
    });

    it('f024 AS2-4 say what the server found wrong with them', () => {
        state.errors = {
            'lines.0.add_ons.1.item_id': 'Laces is not offered any more.',
        };
        counter();
        add('Deep Cleaning');
        expect(line().getByRole('alert').textContent).toBe(
            'Laces is not offered any more.',
        );
    });
});

describe('a photo for an add-on', () => {
    const repaint = () => {
        counter();
        add('Deep Cleaning', 2);
        press('Add-ons of Deep Cleaning 2');
        tap('Repaint');
        done();
    };

    it('f024 AS2-13 is asked for the single item that has it', async () => {
        repaint();
        expect(screen.getByText('Deep Cleaning 2 needs a photo')).toBeTruthy();
        expect(
            line().getAllByRole('button', { name: /^Add photo/ }),
        ).toHaveLength(1);
        await photo('Deep Cleaning 2');
        expect(record()[0]).toMatchObject({
            photos: [{ piece: 2, sha256: 'a'.repeat(64) }],
            add_ons: [{ piece: 2, asks_photo: 'required' }],
        });
        expect(record()[0]).not.toHaveProperty('skip_photo');
    });

    it('f024 AS2-13 can be skipped, which is said on the add-on', () => {
        repaint();
        press('Skip photo of Deep Cleaning 2');
        const [sent] = record();
        expect(sent).not.toHaveProperty('skip_photo');
        expect(sent.add_ons).toMatchObject([{ piece: 2, skip_photo: true }]);
    });

    it('f024 AS2-13 is of the package when that has the add-on', async () => {
        counter();
        add('Shoe Care');
        press('Add-ons of Shoe Care');
        tap('Repaint');
        done();
        await photo('Shoe Care');
        expect(record()[0]).toMatchObject({
            photos: [{ piece: 1 }],
            add_ons: [{ piece: 1, item_id: 'repaint' }],
        });
        expect(total()).toBe('Total₱1,200.00');
    });

    it('f024 AS4-4 is erased with the add-on only after a yes', async () => {
        repaint();
        await photo('Deep Cleaning 2');
        press('Add-ons of Deep Cleaning 2');
        const question = () => within(screen.getByRole('alertdialog'));
        tap('Repaint');
        expect(
            question().getByText(
                'The photo of Deep Cleaning 2 will be erased.',
            ),
        ).toBeTruthy();
        fireEvent.click(question().getByRole('button', { name: 'Keep' }));
        expect(isOn('Repaint')).toBe(true);
        tap('Repaint');
        fireEvent.click(question().getByRole('button', { name: 'Go on' }));
        expect(isOn('Repaint')).toBe(false);
        tap('Repaint');
        done();
        expect(line().queryByRole('button', { name: /^Look/ })).toBeNull();
        expect(screen.getByText('Deep Cleaning 2 needs a photo')).toBeTruthy();
    });

    it('f024 AS4-4 is erased with a pick only after a yes', async () => {
        counter();
        add('Shoe Care');
        await photo('Leather care, Shoe Care');
        press('Extra: Leather care, change');
        const glove = () => dialog().getByRole('radio', { name: /^Glove/ });
        const answer = (name: string) =>
            fireEvent.click(
                within(screen.getByRole('alertdialog')).getByRole('button', {
                    name,
                }),
            );
        fireEvent.click(glove());
        answer('Keep');
        fireEvent.click(glove());
        answer('Go on');
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(button('Extra: Glove cleaning, change')).toBeTruthy();
        expect(line().queryByRole('button', { name: /^Look/ })).toBeNull();
        expect(record()[0]).toMatchObject({
            parts: [{ item_id: 'deep' }, { item_id: 'glove' }],
        });
    });
});
