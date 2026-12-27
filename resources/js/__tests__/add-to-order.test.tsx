import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import QueueChecks from '@/components/QueueChecks';
import SaleList from '@/components/SaleList';
import { startingAsks } from '@/lib/asks';
import type { Family } from '@/lib/variants';
import ItemSales from '@/pages/ItemSales';
import Queue from '@/pages/Queue/Index';
import type {
    CounterItem,
    CounterRow,
    ExtraAddOn,
    OrderRow,
    Sale,
    SoldAddOn,
    Till,
} from '@/types';
import {
    afterRelease,
    bought,
    partOf,
    PHOTO_LIMIT,
    SERVICES,
    servicesAt,
    thingNow,
} from './queueRows';
import { inShop, page as shared, server } from './setupPages';

// Add-ons for an order that is in the queue (024 US8).

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

const NOW = Date.UTC(2026, 11, 27, 6);
const peso = (minor: number) => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});
const item = (
    id: string,
    kind: CounterItem['kind'],
    name: string,
    minor: number,
    more: Partial<CounterItem> = {},
): CounterItem => ({
    id,
    kind,
    name,
    price: peso(minor),
    ...startingAsks(kind),
    tracked: false,
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
    ...more,
});
const offers = (...ids: string[]) => ids.map((id) => ({ id, not_for: [] }));
const SOLE = item('sole', 'service', 'Sole Unyellowing', 15_000, {
    sold: 'add_on',
    one_only: true,
});
const LACES = item('laces', 'product', 'Laces', 8_000, { on_hand: 3 });
const RUSH = item('rush', 'service', 'Rush', 10_000, { sold: 'add_on' });
const DEEP = item('deep', 'service', 'Deep Cleaning', 29_900, {
    add_ons: offers('sole', 'laces', 'rush'),
});
const PLAIN = item('plain', 'service', 'Ironing', 4_000);
const ITEMS = [DEEP, PLAIN, SOLE, LACES, RUSH];
const TILL: Till = {
    open_shift: { id: 'sh1', attendant: 'ana', opened_ms: NOW, others: [] },
    methods: [
        {
            id: 'm1',
            version_id: 'v1',
            name: 'GCash',
            asks_reference: true,
            number: null,
            code: null,
        },
    ],
};
const has = (piece: number, of: CounterItem, quantity = 1): SoldAddOn => ({
    piece,
    item_id: of.id,
    item_name: of.name,
    item_kind: of.kind,
    icon: null,
    colour: null,
    quantity,
    tracked: false,
    queue_id: null,
    asks_photo: 'no',
    no_photo: null,
});
/** Two of Deep Cleaning, the second with its sole done. */
const two = bought('service', 'Deep Cleaning', {
    item_id: 'deep',
    quantity: 2,
    add_ons: [has(2, SOLE)],
});
const order = (more: Partial<OrderRow> = {}): OrderRow => ({
    id: 'o33',
    number: 33,
    name: 'Ana',
    stage: 'in_progress',
    since_ms: NOW,
    sold_ms: NOW,
    last_entry: 'e1',
    runs: [],
    void: null,
    owed: null,
    released: null,
    laundry: null,
    queues: [servicesAt('in_progress', NOW, { undoes_next: 'e1' })],
    releases: [],
    items: [two],
    ...more,
});
const page = (
    of: OrderRow | null,
    items: CounterRow[] = ITEMS,
    families: Family[] = [],
) => (
    <Queue
        released_today={of?.released ? [of] : []}
        queues={[SERVICES]}
        orders={of && !of.released ? [of] : []}
        machines={[]}
        to_check={[]}
        items={items}
        families={families}
        photo_limit={PHOTO_LIMIT}
        till={TILL}
        server_now_ms={NOW}
    />
);
const open = (
    of = order(),
    items: CounterRow[] = ITEMS,
    families: Family[] = [],
) => {
    shared.url = '/shops/shop-1/queue?order=o33';
    const shown = render(page(of, items, families));

    return (next: OrderRow, items: CounterRow[] = ITEMS) =>
        shown.rerender(page(next, items));
};
const top = () => screen.getAllByRole('dialog').at(-1)!;
const button = (name: string | RegExp) =>
    within(top()).getByRole('button', { name });
const press = (name: string | RegExp) => fireEvent.click(button(name));
const tile = (name: string) => {
    const text = within(within(top()).getByRole('toolbar', { name: 'Add-ons' }))
        .getAllByText(name)
        .at(0)!;

    return text.closest('button')!;
};
const tap = (name: string) => fireEvent.click(tile(name));
const addTo = (n: number) => press(`Add-ons of Deep Cleaning ${n}`);
const submit = () => fireEvent.submit(top().querySelector('form')!);
const words = (of: Element) => of.textContent.replaceAll('\u00a0', ' ');

const inSale = (more: Partial<Sale>): Sale => ({
    id: 's1',
    order: { id: 'o33', number: 33, name: 'Ana' },
    name: null,
    ts_ms: NOW,
    arrived_ms: NOW,
    time_certain: true,
    recorded_by: 'ana',
    by_owner: false,
    place: null,
    device: null,
    total: peso(59_800),
    lines: [],
    state: 'recorded',
    voids: [],
    can_request_void: true,
    owed: false,
    payments: [],
    photo_changes: [],
    ...more,
});
const FIRST = inSale({
    order_additions: [
        { id: 's2', ts_ms: NOW, total: peso(23_000), voided: false },
        { id: 's3', ts_ms: NOW, total: peso(8_000), voided: true },
    ],
});
const sales = (...all: Sale[]) =>
    render(<SaleList sales={all} tz="Asia/Manila" />);

beforeEach(() => {
    inShop();
    shared.props.role = 'owner';
    server.to = '';
    server.sent = {};
});
afterEach(cleanup);

describe('add-ons for an open order', () => {
    it('f024 AS8-1 has Add-ons on each single item that offers some', () => {
        open(
            order({
                items: [
                    two,
                    bought('service', 'Ironing', { line: 2, item_id: 'plain' }),
                ],
            }),
        );

        const buttons = within(top()).getAllByRole('button', {
            name: /^Add-ons of/,
        });
        expect(buttons.map((b) => b.getAttribute('aria-label'))).toEqual([
            'Add-ons of Deep Cleaning 1',
            'Add-ons of Deep Cleaning 2',
        ]);
    });

    it('f024 AS8-1 has none once the order is released', () => {
        open(
            order({
                released: {
                    ms: NOW,
                    by: 'ana',
                    device: null,
                    early: false,
                    reason: null,
                },
            }),
        );

        expect(
            within(top()).queryByRole('button', { name: /^Add-ons of/ }),
        ).toBeNull();
    });

    it('f024 AS8-1 has them for the single item it was opened from', () => {
        open();
        addTo(2);
        expect(
            within(top()).getByRole('radio', { name: 'Deep Cleaning 2' }),
        ).toHaveProperty('ariaChecked', 'true');
    });

    it('f024 AS8-2 marks what the single item already has, which stays', () => {
        open();
        addTo(2);

        expect(words(tile('Sole Unyellowing'))).toContain('Has it already');
        expect(tile('Sole Unyellowing').disabled).toBe(true);
        expect(button('Go on')).toHaveProperty('disabled', true);
        expect(words(tile('Laces'))).toContain('₱80.00');
        expect(words(tile('Laces'))).not.toContain('Has it already');
    });

    it('f024 AS8-2 can take more of what is not one only', () => {
        open(
            order({
                items: [{ ...two, add_ons: [has(1, LACES, 2)] }],
            }),
        );
        addTo(1);
        expect(words(tile('Laces'))).toContain('Has it already');
        tap('Laces');
        press('Go on');

        expect(
            words(within(top()).getByRole('list', { name: 'New add-ons' })),
        ).not.toContain('2 × Laces');
        expect(words(top())).toContain('₱80.00');
    });

    it('f024 AS8-2 for all leaves out the one that has it', () => {
        open();
        addTo(1);
        fireEvent.click(within(top()).getByRole('radio', { name: /^All/ }));
        tap('Sole Unyellowing');
        press('Go on');
        submit();

        expect(server.sent.add_ons).toEqual([
            {
                line: 1,
                piece: 1,
                item_id: 'sole',
                quantity: 1,
                shown_minor: 15_000,
            },
        ]);
    });

    it('f024 AS2-18 says which add-on the variant that was bought cannot have', () => {
        const value = (id: string) => ({ id, name: id });
        const type = {
            id: 'type',
            name: 'Type',
            values: [value('Deep'), value('Premium')],
        };
        const variant = (type: string) => ({
            ...DEEP,
            id: type,
            name: `Shoe Cleaning, ${type}`,
            family: 'shoes',
            values: [type],
        });
        const premium = {
            ...variant('Premium'),
            add_ons: [{ id: 'sole', not_for: ['Premium'] }, ...offers('laces')],
        };
        open(
            order({
                items: [
                    bought('service', premium.name, { item_id: 'Premium' }),
                ],
            }),
            [variant('Deep'), premium, SOLE, LACES, RUSH],
            [{ id: 'shoes', name: 'Shoe Cleaning', options: [type] }],
        );
        press('Add-ons of Shoe Cleaning, Premium');
        const sole = tile('Sole Unyellowing');
        expect(sole).toHaveProperty('disabled', true);
        expect(words(sole)).toContain('Not with Premium');
        tap('Laces');
        press('Go on');
        expect(button('Take ₱80.00')).toBeTruthy();
    });

    it('f024 AS8-2 has the offers and the prices of now', () => {
        const next = open();
        addTo(1);
        tap('Sole Unyellowing');
        tap('Laces');
        next(order(), [
            { ...DEEP, add_ons: offers('laces') },
            { ...LACES, price: peso(9_000) },
            SOLE,
        ]);

        expect(within(top()).queryByText('Sole Unyellowing')).toBeNull();
        press('Go on');
        expect(button('Take ₱90.00')).toBeTruthy();
    });

    it('f024 AS8-3 then has only the new ones, what they cost and how it is paid', () => {
        open();
        addTo(1);
        tap('Sole Unyellowing');
        tap('Laces');
        press('Go on');

        const added = within(top()).getByRole('list', { name: 'New add-ons' });
        expect(added.children).toHaveLength(1);
        expect(words(added)).toContain('Sole Unyellowing');
        expect(words(added)).toContain('Laces');
        expect(words(top())).toContain('Total₱230.00');
        expect(button('Take ₱230.00')).toBeTruthy();
        fireEvent.click(within(top()).getByRole('radio', { name: 'GCash' }));
        fireEvent.click(
            within(top()).getByRole('radio', { name: 'Pay later' }),
        );
        expect(button('Add, pay later')).toBeTruthy();
    });

    it('f024 AS8-3 goes back to the add-ons as they were', () => {
        open();
        addTo(1);
        tap('Laces');
        press('Go on');
        press('Back');

        expect(words(top())).toContain('New add-ons₱80.00');
    });

    it('f024 AS8-4 sends them for the order it is open for', () => {
        open();
        addTo(1);
        tap('Laces');
        press('Go on');
        submit();

        expect(server.to).toBe('/orders/o33/additions');
        expect(server.sent).toEqual({
            shift_id: 'sh1',
            submit_key: expect.stringMatching(/^.{16,64}$/),
            payment: 'cash',
            version_id: null,
            reference: null,
            add_ons: [
                {
                    line: 1,
                    piece: 1,
                    item_id: 'laces',
                    quantity: 1,
                    shown_minor: 8_000,
                },
            ],
        });
    });

    it('f024 AS8-4 shows the order again once they are saved', async () => {
        const next = open();
        addTo(1);
        tap('Laces');
        press('Go on');
        submit();
        act(() => server.save({}));
        next(order({ items: [{ ...two, add_ons: [has(1, LACES)] }] }));

        await waitFor(() =>
            expect(
                screen.queryByRole('dialog', { name: 'Add to order 33' }),
            ).toBeNull(),
        );
        expect(within(top()).getAllByText('Laces')[0]).toBeTruthy();
    });

    it.each([
        [{ void: 'voided' }, 'The sale of this order was voided.'],
        [
            {
                released: {
                    ms: NOW,
                    by: 'ana',
                    device: null,
                    early: false,
                    reason: null,
                },
            },
            'This order was already released.',
        ],
    ] as [Partial<OrderRow>, string][])(
        'f024 AS8-1 says so when it is too late (%#)',
        (more, says) => {
            const next = open();
            addTo(1);
            tap('Laces');
            next(order(more));

            expect(within(top()).getByRole('alert').textContent).toBe(says);
        },
    );

    it('f024 AS8-10 asks for no photo and no name', () => {
        open(order(), [
            DEEP,
            { ...SOLE, asks_photo: 'required', asks_name: 'required' },
        ]);
        addTo(1);
        tap('Sole Unyellowing');
        press('Go on');

        expect(top().querySelector('input[type="file"]')).toBeNull();
        expect(within(top()).queryByRole('textbox')).toBeNull();
        expect(button('Take ₱150.00')).toHaveProperty('disabled', false);
    });
});

describe('what new add-ons use', () => {
    const GLUE = item('glue', 'service', 'Reglue', 20_000, {
        sold: 'add_on',
        uses: [{ item_id: 'cleaner', amount: 30 }],
    });
    const cleaner = (on_hand: number): CounterRow => ({
        ...item('cleaner', 'product', 'Shoe Cleaner', 0, {
            unit: 'ml',
            on_hand,
        }),
        sold: 'not_sold',
        price: null,
    });
    const sells = (on_hand: number): CounterRow[] => [
        { ...DEEP, add_ons: offers('glue', 'laces', 'cleaner') },
        GLUE,
        LACES,
        cleaner(on_hand),
    ];
    const pay = (...names: string[]) => {
        addTo(1);
        names.forEach(tap);
        press('Go on');
    };
    const warnings = () =>
        within(top())
            .queryAllByText(/left in stock$/)
            .map((p) => p.textContent);

    it('f027 AS2-7 warns above the total, and can still be saved', () => {
        open(order(), sells(20));
        pay('Reglue');

        expect(warnings()).toEqual(['Shoe Cleaner: only 20 ml left in stock']);
        const warning = within(top()).getByText(/left in stock$/);
        const total = within(top()).getByText('Total');
        expect(
            warning.compareDocumentPosition(total) &
                Node.DOCUMENT_POSITION_FOLLOWING,
        ).toBeTruthy();
        expect(button('Take ₱200.00')).toHaveProperty('disabled', false);
        submit();
        expect(server.to).toBe('/orders/o33/additions');
        expect(server.sent.add_ons).toEqual([
            {
                line: 1,
                piece: 1,
                item_id: 'glue',
                quantity: 1,
                shown_minor: 20_000,
            },
        ]);
    });

    it('f027 AS2-7 counts what is added for all of them', () => {
        open(order(), sells(50));
        addTo(1);
        fireEvent.click(within(top()).getByRole('radio', { name: /^All/ }));
        tap('Reglue');
        press('Go on');

        expect(warnings()).toEqual(['Shoe Cleaner: only 50 ml left in stock']);
    });

    it('f027 AS2-7 does not count again what the order has already', () => {
        open(
            order({ items: [{ ...two, add_ons: [has(2, GLUE)] }] }),
            sells(30),
        );
        pay('Reglue');

        expect(warnings()).toEqual([]);
    });

    it('f027 AS2-7 says so when there is none left', () => {
        open(order(), sells(-10));
        pay('Reglue');

        expect(warnings()).toEqual(['Shoe Cleaner: none left in stock']);
    });

    it('f027 AS2-9 counts first what is sold of it', () => {
        const last = { ...LACES, on_hand: 1 };
        open(order(), [
            { ...DEEP, add_ons: offers('glue', 'laces') },
            { ...GLUE, uses: [{ item_id: 'laces', amount: 1 }] },
            last,
        ]);
        pay('Reglue', 'Laces');

        expect(warnings()).toEqual(['Laces: none left in stock']);
        expect(button('Take ₱280.00')).toHaveProperty('disabled', false);
    });

    it('f027 AS2-6 offers no product that is not sold, and lists nothing used', () => {
        open(order(), sells(500));
        addTo(1);
        expect(within(top()).queryByText('Shoe Cleaner')).toBeNull();
        tap('Reglue');
        press('Go on');

        expect(words(top())).not.toContain('Shoe Cleaner');
    });
});

describe('what is owed', () => {
    it('f024 AS8-6 says all that is owed and takes it in one payment', () => {
        open(order({ owed: peso(82_800) }));

        expect(words(top())).toContain('Owed₱828.00');
        expect(
            within(top()).getAllByRole('button', { name: 'Take payment' }),
        ).toHaveLength(1);
        press('Take payment');
        expect(words(top())).toContain('Owed₱828.00');
        submit();
        expect(server.to).toBe('/orders/o33/payments');
    });
});

describe('the sales of the order', () => {
    it('f024 AS8-5 name the order and each other', () => {
        const added: ExtraAddOn[] = [];
        sales(
            FIRST,
            inSale({
                id: 's2',
                order: null,
                total: peso(23_000),
                adds_to: { id: 'o33', number: 33, name: 'Ana', sale_id: 's1' },
                add_ons: added,
            }),
        );

        const later = screen.getByRole('list', { name: 'Added later' });
        expect([...later.children].map(words)).toEqual([
            expect.stringMatching(/₱230.00$/),
            expect.stringMatching(/ · Voided₱80.00$/),
        ]);
        const link = screen.getByRole('link', {
            name: 'Added to order 33 Ana',
        });
        expect(link.getAttribute('href')).toBe('/orders/o33');
    });

    it('f024 AS8-9 to void the first says what else is voided', () => {
        sales(FIRST);
        fireEvent.click(screen.getByRole('button', { name: 'Void sale' }));

        expect(words(top())).toContain(
            'This also voids what was added later: ₱230.00.',
        );
    });

    it('f024 AS8-9 to void one that was added says nothing of others', () => {
        sales(inSale({ id: 's2', order: null }));
        fireEvent.click(screen.getByRole('button', { name: 'Void sale' }));

        expect(words(top())).not.toContain('This also voids');
    });

    it('f024 AS8-12 count an extra add-on in Item totals', () => {
        render(
            <ItemSales
                filters={{ from: null, to: null }}
                view="sold"
                fields={{}}
                rows={[
                    {
                        item_id: 'laces',
                        name: 'Laces',
                        kind: 'product',
                        icon: null,
                        colour: null,
                        quantity: 3,
                        as_add_on: 1,
                        amount: peso(24_000),
                        unpaid: peso(8_000),
                    },
                ]}
                total={peso(24_000)}
                unpaid={peso(8_000)}
            />,
        );

        expect(screen.getByText(/1 as an add-on/)).toBeTruthy();
    });
});

it('f024 AS8-11 says what a tablet added too late or twice', () => {
    const of = { order_id: 'o33', number: 33 };
    render(
        <QueueChecks
            checks={[
                { ...of, what: 'added_after_release' },
                { ...of, what: 'added_after_void' },
                {
                    ...of,
                    what: 'added_twice',
                    item: 'Sole Unyellowing',
                    with: 'Deep Cleaning 2',
                },
            ]}
            tz="Asia/Manila"
        />,
    );

    for (const says of [
        'Added after order 33 was released.',
        'Added after order 33 was voided.',
        'Sole Unyellowing was added twice to Deep Cleaning 2.',
    ]) {
        expect(screen.getByText(says)).toBeTruthy();
    }
});

describe('an order of which some is released', () => {
    it('f028 FR-024 offers add-ons only for what is still in the shop', () => {
        const three = { ...two, quantity: 3 };
        const things = [1, 2, 3].map((piece) => ({ line: 1, piece }));
        const queues = [
            partOf(
                SERVICES,
                things.map((thing) => thingNow('services-1', thing)),
            ),
        ];
        open(
            afterRelease(order({ items: [three], queues }), {
                things: [things[0]],
            }),
        );
        const add = within(top()).getAllByRole('button', { name: /^Add/ });
        expect(add).toHaveLength(2);
        fireEvent.click(add[0]);

        const which = within(top())
            .getAllByRole('radio')
            .map((r) => r.textContent);
        expect(which).toEqual(['All 2', '2', '3']);
    });
});
