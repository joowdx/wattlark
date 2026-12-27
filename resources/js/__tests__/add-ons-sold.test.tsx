import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { shownOf } from '@/lib/queueParts';
import Bought from '@/components/Bought';
import HeldRecordCard from '@/components/HeldRecordCard';
import OrderRow from '@/components/OrderRow';
import SaleList from '@/components/SaleList';
import ItemSales from '@/pages/ItemSales';
import type {
    HeldRecordRow,
    OrderRow as Order,
    Sale,
    SaleAddOn,
    SaleLine,
    SoldAddOn,
    SoldPackage,
} from '@/types';
import { bought, partOf, SERVICES, thingNow } from './queueRows';

// What was taken on top, wherever something sold is shown (024 US5).

const page = vi.hoisted(() => ({
    props: {
        role: 'owner',
        labels: { statuses: {} },
        currentShop: {
            id: 'shop-1',
            time_zone: 'Asia/Manila',
            currency: 'PHP',
        },
    },
}));

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Link: ({ href, children }: ComponentProps<'a'>) => (
        <a href={href}>{children}</a>
    ),
    usePage: () => page,
}));

afterEach(cleanup);

const TZ = 'Asia/Manila';
const NOW = Date.UTC(2026, 11, 27, 6);
const peso = (minor: number) => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});
const inQueue = (
    piece: number,
    item_name: string,
    more: Partial<SoldAddOn> = {},
): SoldAddOn => ({
    piece,
    item_id: item_name,
    item_name,
    item_kind: 'service',
    icon: null,
    colour: null,
    quantity: 1,
    tracked: false,
    queue_id: null,
    asks_photo: 'no',
    no_photo: null,
    ...more,
});
const inSale = (
    piece: number,
    item_name: string,
    quantity: number,
    each: number,
): SaleAddOn => ({
    piece,
    item_id: item_name,
    item_name,
    item_kind: 'service',
    icon: null,
    colour: null,
    quantity,
    unit_price: peso(each),
    total: peso(each * quantity),
    no_photo: null,
});
const line = (more: Partial<SaleLine> = {}) =>
    ({
        item_id: 'deep',
        item_name: 'Deep Cleaning',
        item_kind: 'service',
        icon: null,
        colour: null,
        quantity: 2,
        unit_price: peso(29_900),
        line_total: peso(59_800),
        parts: [],
        photos: [],
        no_photo: null,
        add_ons: [],
        ...more,
    }) as SaleLine;
const sale = (more: Partial<Sale> = {}): Sale => ({
    id: 'sale1',
    order: { id: 'o33', number: 33, name: 'Ana' },
    name: null,
    ts_ms: NOW,
    arrived_ms: NOW,
    time_certain: true,
    recorded_by: 'ana',
    by_owner: false,
    place: null,
    device: null,
    total: peso(74_800),
    lines: [line()],
    state: 'recorded',
    voids: [],
    can_request_void: false,
    owed: false,
    payments: [],
    photo_changes: [],
    ...more,
});
const care: SoldPackage = {
    line_no: 2,
    item_id: 'care',
    name: 'Shoe Care',
    icon: null,
    colour: null,
    quantity: 2,
    queue_id: null,
    photos: [],
};
const order = (more: Partial<Order> = {}): Order => ({
    id: 'o33',
    number: 33,
    name: 'Ana',
    stage: 'in_progress',
    since_ms: NOW,
    sold_ms: NOW,
    last_entry: null,
    laundry: null,
    queues: [
        partOf(
            SERVICES,
            [1, 2].map((piece) =>
                thingNow('services-1', { line: 1, piece }, { since_ms: NOW }),
            ),
        ),
    ],
    releases: [],
    items: [bought('service', 'Deep Cleaning', { quantity: 2, tracked: true })],
    runs: [],
    void: null,
    owed: null,
    released: null,
    ...more,
});

const rowsOf = (name: string) => [
    ...screen.getByRole('list', { name }).children,
];

describe('the sheet of an order', () => {
    const show = (items: Order['items']) =>
        render(
            <>
                <h3 id="bought">Bought</h3>
                <Bought items={items} labelledBy="bought" tz={TZ} />
            </>,
        );

    it('f024 AS5-1 has each add-on under its single item, with how many and no amount', () => {
        const { container } = show([
            bought('service', 'Deep Cleaning', {
                quantity: 2,
                add_ons: [
                    inQueue(2, 'Sole Unyellowing'),
                    inQueue(2, 'Laces', { item_kind: 'product', quantity: 2 }),
                ],
            }),
        ]);

        const [second, ...others] = rowsOf('Each Deep Cleaning');
        expect(others).toEqual([]);
        expect(second.textContent).toBe('2Sole Unyellowing2\u00a0×\u00a0Laces');
        expect(second.querySelectorAll('svg, img').length).toBe(2);
        expect(container.textContent).not.toContain('₱');
    });

    it('f024 AS5-1 numbers the single items through all the lines they were sold on', () => {
        const of = (line: number, name: string) =>
            bought('service', 'Deep Cleaning', {
                line,
                add_ons: [inQueue(1, name)],
            });
        show([of(1, 'Rush'), of(2, 'Laces')]);

        expect(rowsOf('Each Deep Cleaning').map((r) => r.textContent)).toEqual([
            '1Rush',
            '2Laces',
        ]);
    });

    it('f024 AS5-1 has what was taken with a package under the package, not its items', () => {
        const part = (part: number, name: string, add_ons: SoldAddOn[]) =>
            bought('service', name, {
                line: 2,
                part,
                quantity: 2,
                package: care,
                add_ons,
            });
        show([
            part(1, 'Deep Cleaning', [inQueue(2, 'Rush')]),
            part(2, 'Water Repellent', []),
        ]);

        expect(rowsOf('Each Shoe Care').map((r) => r.textContent)).toEqual([
            '2Rush',
        ]);
        expect(screen.queryByRole('list', { name: /Each Deep/ })).toBeNull();
    });

    it('f024 AS5-1 adds up the same one that was taken again later', () => {
        show([
            bought('service', 'Deep Cleaning', {
                add_ons: [
                    inQueue(1, 'Laces', { item_kind: 'product' }),
                    inQueue(1, 'Laces', { item_kind: 'product' }),
                ],
            }),
        ]);

        expect(rowsOf('Each Deep Cleaning')[0].textContent).toBe(
            '2\u00a0×\u00a0Laces',
        );
    });
});

describe('the row of an order', () => {
    const show = (names: string[]) => {
        const of = order({
            items: [
                bought('service', 'Deep Cleaning', {
                    quantity: 2,
                    queue_id: SERVICES.id,
                    add_ons: names.map((name, i) => inQueue((i % 2) + 1, name)),
                }),
            ],
        });
        render(
            <OrderRow
                order={of}
                part={SERVICES.id}
                queues={[SERVICES]}
                here={shownOf(of, SERVICES.id, [SERVICES])}
                machines={[]}
                now={NOW}
                tz={TZ}
                onOpen={() => {}}
            />,
        );

        return screen.getByRole('button');
    };

    it('f024 AS5-2 names the add-ons, each once', () => {
        const row = show(['Rush', 'Rush', 'Laces']);

        expect(within(row).getByText('Rush, Laces')).toBeTruthy();
        expect(row.querySelector('.sr-only')!.textContent).toContain(
            'add-ons: Rush, Laces',
        );
    });

    it('f024 AS5-2 says how many more there are than two', () => {
        const row = show(['Rush', 'Laces', 'Sole Unyellowing', 'Repellent']);

        expect(within(row).getByText('Rush, Laces and 2 more')).toBeTruthy();
    });

    it('f024 AS5-2 says nothing of an order without any', () => {
        expect(show([]).textContent).not.toMatch(/add-ons/i);
    });
});

describe('a sale in a list', () => {
    const show = (of: Sale) => render(<SaleList sales={[of]} tz={TZ} />);

    it('f024 AS5-3 has each add-on under its single item with how many, the price of one and the amount', () => {
        show(
            sale({
                lines: [line({ add_ons: [inSale(2, 'Laces', 2, 8_000)] })],
            }),
        );

        const [second, ...others] = rowsOf('Each Deep Cleaning');
        expect(others).toEqual([]);
        expect(second.textContent).toBe('2Laces2 × ₱80.00₱160.00');
    });

    it('f024 AS5-3 has what was taken with a package after what was in it', () => {
        show(
            sale({
                lines: [
                    line({
                        item_name: 'Shoe Care',
                        item_kind: 'package',
                        quantity: 1,
                        parts: [
                            {
                                item_id: 'deep',
                                item_name: 'Deep Cleaning',
                                item_kind: 'service',
                                icon: null,
                                colour: null,
                                quantity: 1,
                                photos: [],
                                no_photo: null,
                            } as unknown as SaleLine['parts'][number],
                        ],
                        add_ons: [inSale(1, 'Rush', 1, 10_000)],
                    }),
                ],
            }),
        );

        const inside = screen.getByRole('list', { name: 'In Shoe Care' });
        const each = screen.getByRole('list', { name: 'Each Shoe Care' });
        expect(each.textContent).toBe('Rush1 × ₱100.00₱100.00');
        expect(
            inside.compareDocumentPosition(each) &
                Node.DOCUMENT_POSITION_FOLLOWING,
        ).toBeTruthy();
    });

    it('f024 AS5-3 of an extra sale says which single item each is for', () => {
        show(
            sale({
                order: null,
                adds_to: {
                    id: 'o33',
                    number: 33,
                    name: 'Ana',
                    sale_id: 'sale1',
                },
                lines: [],
                add_ons: [
                    {
                        line: 1,
                        with: 'Deep Cleaning',
                        ...inSale(2, 'Sole Unyellowing', 1, 15_000),
                    },
                ],
            }),
        );

        expect(rowsOf('Deep Cleaning 2')[0].textContent).toBe(
            'Sole Unyellowing1 × ₱150.00₱150.00',
        );
    });

    it('f024 AS5-3 says why an add-on has no photo', () => {
        show(
            sale({
                lines: [
                    line({
                        add_ons: [
                            {
                                ...inSale(2, 'Rush', 1, 10_000),
                                no_photo: 'camera',
                            },
                        ],
                    }),
                ],
            }),
        );

        expect(screen.getByText(/camera/i)).toBeTruthy();
    });

    it('f024 AS5-4 has the name and the price that came with the sale', () => {
        // The price list of the page has other ones by now; the lists of sales never look at it.
        const old = inSale(1, 'Yellow soles', 1, 12_000);
        show(sale({ lines: [line({ quantity: 1, add_ons: [old] })] }));

        expect(rowsOf('Each Deep Cleaning')[0].textContent).toBe(
            'Yellow soles1 × ₱120.00₱120.00',
        );
    });
});

describe('a held sale', () => {
    const held = (content: object) =>
        render(
            <HeldRecordCard
                record={
                    {
                        id: 'held1',
                        kind: 'sale',
                        reason: 'unknown_price',
                        reason_detail: null,
                        ts_ms: NOW,
                        arrived_ms: NOW,
                        time_certain: true,
                        attendant: 'ana',
                        username: 'ana',
                        device: 'Tablet',
                        decision: null,
                        content: {
                            type: 'sale',
                            sale_id: null,
                            order_number: 33,
                            name: 'Ana',
                            name_missing: false,
                            total: peso(74_800),
                            payment: 'cash',
                            method: null,
                            reference: null,
                            ref_source: null,
                            ref_read: null,
                            photo: 'none',
                            receipt_amount: null,
                            old_details: false,
                            deleted_method: false,
                            adds_to: null,
                            add_ons: [],
                            lines: [],
                            ...content,
                        },
                    } as unknown as HeldRecordRow
                }
            />,
        );
    const taken = (piece: number, item_name: string, quantity: number) => ({
        piece,
        item_id: item_name,
        item_name,
        quantity,
        unit_price: peso(8_000),
    });

    it('f024 AS5-3 has each add-on under its single item with how many and its price', () => {
        held({
            lines: [
                {
                    name: 'Deep Cleaning',
                    quantity: 2,
                    unit_price: peso(29_900),
                    parts: [],
                    photos: 0,
                    no_photo: null,
                    asks_photo: 'no',
                    add_ons: [taken(2, 'Laces', 2)],
                },
            ],
        });

        expect(
            screen.getByText('Deep Cleaning 2: 2 × Laces, ₱80.00 each'),
        ).toBeTruthy();
    });

    it('f024 AS5-3 of an extra sale names the order and the single item', () => {
        held({
            order_number: null,
            name: null,
            adds_to: { id: 'o33', number: 33, name: 'Ana' },
            add_ons: [{ with: 'Deep Cleaning', ...taken(2, 'Laces', 1) }],
        });

        expect(
            screen.getByText('Deep Cleaning 2: 1 × Laces, ₱80.00 each'),
        ).toBeTruthy();
        expect(screen.getByText(/Added to/).textContent).toBe(
            'Added to order 33 Ana',
        );
    });
});

describe('Item totals', () => {
    type Props = ComponentProps<typeof ItemSales>;
    type Row = Props['rows'][number];
    const row = (
        name: string,
        kind: Row['kind'],
        quantity: number,
        minor: number,
        more: Partial<Row> = {},
    ): Row => ({
        item_id: name,
        name,
        kind,
        icon: null,
        colour: null,
        quantity,
        as_add_on: 0,
        amount: peso(minor),
        unpaid: peso(0),
        ...more,
    });
    const show = (view: Props['view'], rows: Row[]) =>
        render(
            <ItemSales
                filters={{ from: null, to: null }}
                view={view}
                fields={{}}
                rows={rows}
                total={peso(rows.reduce((sum, r) => sum + r.amount.minor, 0))}
                unpaid={peso(0)}
            />,
        );
    const cells = (name: string) => {
        const text = screen.getAllByText(name)[0];

        return within(text.closest('tr')!)
            .getAllByRole('cell')
            .map((cell) => cell.textContent);
    };

    it.each(['sold', 'items'] as const)(
        'f024 AS5-5 says on the row of an add-on how many were taken as one (%s)',
        (view) => {
            show(view, [
                row('Deep Cleaning', 'service', 8, 239_200),
                row('Rush', 'service', 7, 70_000, { as_add_on: 6 }),
            ]);

            expect(cells('Rush').join(' ')).toMatch(
                /Service · 6 as an add-on Sold7 Amount₱700.00/,
            );
            expect(cells('Deep Cleaning').join(' ')).not.toContain('add-on');
        },
    );

    it('f024 AS5-6 the shares of a package add up to its price without its add-on', () => {
        show('sold', [
            row('Shoe Care', 'package', 1, 39_900, {
                items: [
                    row('Deep Cleaning', 'service', 1, 28_476),
                    row('Water Repellent', 'service', 1, 11_424),
                ],
            }),
            row('Rush', 'service', 1, 10_000, { as_add_on: 1 }),
        ]);
        fireEvent.click(
            screen.getByRole('button', { name: 'What was in Shoe Care' }),
        );

        const amount = (name: string) =>
            Number(cells(name).join(' ').split('₱')[1]);
        expect(amount('Deep Cleaning') + amount('Water Repellent')).toBeCloseTo(
            amount('Shoe Care'),
        );
        expect(amount('Rush')).toBe(100);
    });
});
