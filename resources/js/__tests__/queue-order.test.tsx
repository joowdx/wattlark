import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import OrderPage from '@/pages/Queue/Order';
import Released from '@/pages/Queue/Released';
import type {
    OrderRow,
    OrderStep,
    RunRow,
    Sale,
    SalePhotoChange,
} from '@/types';
import { afterRelease, bought, laundryOnly, pairsOf, SHOES } from './queueRows';
import type { LaundryRow } from './queueRows';

// An order's own page, and the orders given back (014 US5, contracts/owner-web.md).

const page = vi.hoisted(() => ({ got: [] as unknown[], news: [] as string[] }));

vi.mock('@/hooks/useLiveShop', () => ({
    useQueueNews: (only: string[]) => (page.news = only),
}));

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        url: '/orders/o27',
        flash: {},
        props: {
            role: 'owner',
            currentShop: { id: 's1', time_zone: 'Asia/Manila' },
            frame: { server_now_ms: NOW },
            labels: { statuses: {} },
        },
    }),
    router: {
        get: (url: string, data: object) => page.got.push({ url, data }),
        reload: vi.fn(),
    },
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
    Form: () => null,
}));

/** Jan 15, 2:05 PM in Manila. */
const NOW = Date.UTC(2026, 0, 15, 6, 5);
const MIN = 60_000;

const run = (kind: RunRow['kind'], no = 1, more: Partial<RunRow> = {}) =>
    ({
        kind,
        no,
        item: kind === 'washer' ? 'Wash' : 'Dry',
        state: 'waiting',
        machine: null,
        put_in_ms: null,
        finished_ms: null,
        again: false,
        old_run_until_ms: null,
        reason: null,
        ...more,
    }) as RunRow;
const order = (more: Partial<LaundryRow> = {}): OrderRow =>
    laundryOnly({
        id: 'o27',
        number: 27,
        name: 'Ana',
        stage: 'washing',
        since_ms: NOW - 40 * MIN,
        sold_ms: NOW - 60 * MIN,
        last_entry: 'e1',
        undoes_next: 'e1',
        items: [bought('washer', 'Wash'), bought('dryer', 'Dry')],
        runs: [
            run('washer', 1, {
                state: 'in',
                machine: { id: 'm2', name: 'Washer 2' },
                put_in_ms: NOW - 40 * MIN,
            }),
            run('dryer'),
        ],
        void: null,
        owed: null,
        released: null,
        ...more,
    });
const money = (minor: number, text: string) => ({ minor, text });
const sale = {
    id: 'sale1',
    order: { id: 'o27', number: 27, name: 'Ana' },
    ts_ms: NOW - 60 * MIN,
    arrived_ms: NOW - 60 * MIN,
    time_certain: true,
    recorded_by: 'jun',
    by_owner: false,
    place: { shift_id: 'sh1', attendant: 'jun' },
    device: 'Tablet 1',
    total: money(11_000, '₱110.00'),
    method: null,
    lines: [
        {
            item_name: 'Wash',
            item_kind: 'washer',
            photos: [],
            quantity: 1,
            line_total: money(6_000, '₱60.00'),
            parts: [],
            add_ons: [],
        },
    ],
    state: 'recorded',
    voids: [],
    can_request_void: false,
    owed: false,
    payments: [],
    photo_changes: [],
    photo: 'none',
} as unknown as Sale;

const step = (id: string, more: Partial<OrderStep> = {}) =>
    ({
        id,
        step: 'put_in',
        run: { kind: 'washer', no: 1 },
        machine: 'Washer 2',
        undoes: null,
        running: null,
        reason: null,
        by: 'jun',
        device: 'Tablet 1',
        ts_ms: NOW - 40 * MIN,
        arrived_ms: NOW - 40 * MIN,
        late: false,
        time_certain: true,
        outcome: 'stands',
        ...more,
    }) as OrderStep;
const open = (
    steps: OrderStep[],
    more: Partial<OrderRow> = {},
    canMark = true,
    sold: Sale = sale,
) =>
    render(
        <OrderPage
            order={{ ...order(more), ...more }}
            sale={sold}
            steps={steps}
            till={{ open_shift: null, methods: [] }}
            shop_id="s1"
            time_zone="Asia/Manila"
            can_mark={canMark}
            queues={[SHOES]}
            server_now_ms={NOW}
        />,
    );
const steps = () =>
    within(screen.getByRole('table', { name: 'Steps' }))
        .getAllByRole('row')
        .slice(1)
        .map((r) => r.textContent);
const hrefOf = (name: string | RegExp) =>
    screen.getByRole('link', { name }).getAttribute('href');

beforeEach(() => {
    vi.useFakeTimers({ now: NOW });
    page.got.length = 0;
});

afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('an order', () => {
    it('f021 AS5-5 says once, below what was bought, which photos changed', () => {
        const photo = {
            id: 'p1',
            piece: 1,
            sha256: 'a'.repeat(64),
            taken_ms: NOW,
            time_certain: true,
            state: 'here',
            erased_ms: null,
        } as const;
        const change: SalePhotoChange = {
            id: 'c1',
            change: 'replaced',
            item: 'Helmet cleaning 1',
            photo,
            by: 'jun',
            phone: 'Tablet 1',
            ts_ms: NOW,
            arrived_ms: NOW,
            late: false,
            time_certain: true,
            after_start: true,
        };
        open([], {}, true, { ...sale, photo_changes: [change] });
        const bought = screen.getByText('Bought').closest('section')!;
        within(bought).getByText('Changed after the sale');
        within(bought).getByText('Photo replaced');
        within(bought).getByText('The work had already started.');
        expect(screen.getAllByText('Changed after the sale')).toHaveLength(1);
        expect(
            screen.queryByRole('button', { name: /Take again|Remove|Add/ }),
        ).toBeNull();
    });

    it('f014 AS5-3 lists each step with who, when and on which tablet', () => {
        open([
            step('e1'),
            step('e2', {
                step: 'not_done',
                run: { kind: 'dryer', no: 1 },
                machine: null,
                reason: 'Hangs it at home',
                by: 'owner',
                device: null,
                ts_ms: NOW,
                arrived_ms: NOW,
            }),
        ]);
        const [first, second] = steps();

        expect(first).toContain('Wash put in Washer 2');
        expect(first).toContain('1:25 PM');
        expect(first).toContain('jun · Tablet 1');
        expect(first).not.toContain('Arrived later');
        expect(second).toContain('Dry not done');
        expect(second).toContain('Hangs it at home');
        expect(second).toContain('owner');
    });

    it('f014 AS5-3 says what arrived later, was taken back or had no effect, and why', () => {
        open([
            step('e1', { late: true, arrived_ms: NOW }),
            step('e2', {
                machine: 'Washer 1',
                outcome: 'no_effect',
                why: 'already_put_in',
            }),
            step('e3', {
                step: 'packed',
                run: null,
                machine: null,
                outcome: 'taken_back',
            }),
            step('e4', {
                step: 'undo',
                run: null,
                machine: null,
                undoes: 'e3',
            }),
        ]);
        const [late, idle, back, undo] = steps();

        expect(late).toContain('Arrived later, at 2:05 PM');
        expect(idle).toContain(
            'Had no effect: it was already put in a machine.',
        );
        expect(back).toContain('Taken back');
        expect(undo).toContain('Took back: Packed');
    });

    it('f014 AS5-3 numbers the washes only when several have the same name', () => {
        open([step('e1', { run: { kind: 'washer', no: 2 } })], {
            runs: [run('washer', 1), run('washer', 2)],
        });

        expect(steps()[0]).toContain('Wash 2 put in Washer 2');
    });

    it('f017 FR-005 says what was said about a machine that ran', () => {
        open([
            step('e1', { running: 'in_it' }),
            step('e2', { step: 'move', running: 'stopped' }),
        ]);
        const [first, second] = steps();

        expect(first).toContain(
            'Wash put in Washer 2. It was already running.',
        );
        expect(second).toContain(
            'Wash is in Washer 2 instead. The machine had stopped.',
        );
    });

    it('f014 AS5-1 shows its stage, its machine, its sale, and the way to its next step', () => {
        open([step('e1')]);

        expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
            'Order 27',
        );
        expect(screen.getByRole('banner').textContent).toContain('Ana');
        expect(screen.getByRole('banner').textContent).toContain('Washing');
        expect(
            screen.getByRole('list', { name: 'Washes and dries' }).textContent,
        ).toContain('In Washer 2 since today, 1:25 PM');
        expect(screen.getByText('₱110.00')).toBeTruthy();
        expect(hrefOf("Open jun's shift")).toBe('/shifts/sh1');
        expect(hrefOf('Mark a step')).toBe('/shops/s1/queue?order=o27');
    });

    it('f014 AS5-1 says on which day it was put in a machine', () => {
        const machine = { id: 'm2', name: 'Washer 2' };
        const put_in_ms = NOW - 24 * 60 * MIN;
        open([step('e1')], {
            runs: [run('washer', 1, { state: 'out', machine, put_in_ms })],
        });

        expect(
            screen.getByRole('list', { name: 'Washes and dries' }).textContent,
        ).toContain('Was in Washer 2 from Jan 14, 2:05 PM');
    });

    it('f014 AS5-1 offers no step for an order the queue no longer opens', () => {
        open([step('e1')], { void: 'voided' }, false);

        expect(screen.queryByRole('link', { name: 'Mark a step' })).toBeNull();
        expect(page.news).toContain('can_mark');
    });

    it('f014 AS5-3 says that its sale is voided', () => {
        open([step('e1')], { void: 'voided' });

        expect(screen.getByRole('banner').textContent).toContain('Voided');
    });
});

describe('released orders', () => {
    const gone = (number: number, more: object = {}) =>
        order({
            id: `o${number}`,
            number,
            name: null,
            stage: 'released',
            released: {
                ms: NOW - 5 * MIN,
                by: 'jun',
                device: 'Tablet 1',
                early: false,
                reason: null,
                ...more,
            },
        });
    const list = (orders: OrderRow[], fields = {}) =>
        render(
            <Released
                orders={orders}
                people={[
                    { id: 'u1', username: 'jun' },
                    { id: 'u2', username: 'owner' },
                ]}
                filters={{ day: '2026-01-15', released_by: '' }}
                fields={fields}
            />,
        );

    it('f014 AS5-4 are listed with when, by whom, on which tablet, and what was released early', () => {
        list([
            gone(27),
            gone(26, { early: true, reason: 'Wants it wet', device: null }),
        ]);
        const [first, second] = within(
            screen.getByRole('table', { name: 'Released' }),
        )
            .getAllByRole('row')
            .slice(1);

        expect(first.textContent).toContain('2:00 PM');
        expect(first.textContent).toContain('jun · Tablet 1');
        expect(first.textContent).not.toContain('Released early');
        expect(
            within(first)
                .getByRole('link', { name: /27/ })
                .getAttribute('href'),
        ).toBe('/orders/o27');
        expect(second.textContent).toContain('Released early: Wants it wet');
    });

    it('f014 AS8-9 keep the number of unpaid orders beside them up to date', () => {
        list([]);

        expect(page.news).toEqual(['orders', 'unpaidOrders']);
    });

    it('f014 AS5-4 are asked for by day and by who released them', () => {
        const { container } = list([]);
        expect(screen.getByText('No order was released.')).toBeTruthy();
        fireEvent.submit(container.querySelector('form')!);

        expect(page.got).toEqual([
            { url: '/shops/s1/released', data: { day: '2026-01-15' } },
        ]);
    });

    it('f014 AS5-4 say which filter is wrong', () => {
        list([], { day: 'This is not a day.' });

        expect(screen.getByText('This is not a day.')).toBeTruthy();
        expect(screen.queryByText('No order was released.')).toBeNull();
    });
});

describe('an order in a queue of the owner', () => {
    const shoes = (of: OrderRow, more: Partial<OrderStep>[]) =>
        open(
            more.map((s, i) =>
                step(`s${i}`, { run: null, machine: null, ...s }),
            ),
            of,
        );

    it('f028 AS3-3 has every step under the name that it had then', () => {
        shoes(pairsOf(27, ['q1-1', 'q1-0'], NOW), [
            {
                step: 'started',
                step_name: 'Washing',
                things: [{ line: 1, piece: 1 }],
            },
            {
                step: 'undo',
                undoes: 's0',
                things: [{ line: 1, piece: 1 }],
            },
        ]);

        expect(steps()[0]).toContain('Shoe cleaning 1: Washing');
        expect(steps()[1]).toContain('Washing');
    });

    it('f028 AS4-4 says of which some is released, what, when and by whom', () => {
        const of = afterRelease(pairsOf(27, ['ready', 'q1-1'], NOW), {
            ms: NOW,
            by: 'ana',
            things: [{ line: 1, piece: 1 }],
        });
        shoes(of, []);

        expect(screen.getByText('Some released')).toBeTruthy();
        const released = screen.getByRole('region', { name: 'Released' });
        expect(released.textContent).toContain('Shoe cleaning 1');
        expect(released.textContent).toContain(
            'Released today, 2:05 PM, by ana.',
        );
    });
});
