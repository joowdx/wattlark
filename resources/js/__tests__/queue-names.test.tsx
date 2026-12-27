import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import OrderPage from '@/pages/Queue/Order';
import Queue from '@/pages/Queue/Index';
import type {
    OrderRow,
    OrderStep,
    QueueMachine,
    RunRow,
    Sale,
    SoldItem,
    SoldPackage,
} from '@/types';
import { bought as soldItem, laundryOnly, PHOTO_LIMIT } from './queueRows';
import type { LaundryRow } from './queueRows';

// The owner's queue names what was bought (018 US7, contracts/owner-web.md "Queue").

vi.mock('@/hooks/useLiveShop', () => ({ useQueueNews: () => {} }));

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        url: '/shops/s1/queue',
        flash: {},
        props: {
            role: 'owner',
            currentShop: { id: 's1', time_zone: 'Asia/Manila' },
            labels: { statuses: { running: 'Running' } },
        },
    }),
    router: { post: () => {}, reload: () => {}, replace: () => {} },
    Link: ({ children, href }: ComponentProps<'a'>) => (
        <a href={href}>{children}</a>
    ),
    Form: () => null,
}));

const NOW = Date.UTC(2026, 0, 15, 6, 5);
const MIN = 60_000;

const run = (
    kind: RunRow['kind'],
    no: number,
    item: string,
    more: Partial<RunRow> = {},
): RunRow => ({
    kind,
    no,
    item,
    state: 'waiting',
    machine: null,
    put_in_ms: null,
    finished_ms: null,
    again: false,
    old_run_until_ms: null,
    reason: null,
    ...more,
});
const inWasher1: Partial<RunRow> = {
    state: 'in',
    machine: { id: 'w1', name: 'Washer 1' },
    put_in_ms: NOW - 40 * MIN,
};
const sold = (
    kind: SoldItem['kind'],
    name: string,
    quantity = 1,
    from: SoldPackage | null = null,
): SoldItem => soldItem(kind, name, { quantity, package: from });
const order = (runs: RunRow[], more: Partial<LaundryRow> = {}): OrderRow =>
    laundryOnly({
        id: 'o27',
        number: 27,
        name: 'Ana',
        stage: 'to_wash',
        since_ms: NOW - 25 * MIN,
        sold_ms: NOW - 60 * MIN,
        last_entry: null,
        undoes_next: null,
        items: [],
        runs,
        void: null,
        owed: null,
        released: null,
        ...more,
    });
const full = (line_no = 1, quantity = 1): SoldPackage => ({
    line_no,
    item_id: 'full',
    name: 'Full',
    icon: null,
    colour: null,
    quantity,
    queue_id: null,
    photos: [],
});
const MACHINES = [
    {
        id: 'w1',
        name: 'Washer 1',
        kind: 'washer',
        status: { code: 'running', since_ms: NOW - 12 * MIN },
        orders: [],
    } as unknown as QueueMachine,
];
const till = { open_shift: null, methods: [] };

const show = (of: OrderRow) =>
    render(
        <Queue
            released_today={[]}
            queues={[]}
            to_check={[]}
            items={[]}
            families={[]}
            photo_limit={PHOTO_LIMIT}
            orders={[of]}
            machines={MACHINES}
            till={till}
            server_now_ms={NOW}
        />,
    );
const row = () => document.querySelector<HTMLElement>('[data-order="27"]')!;
const names = () => row().querySelector('[data-names]')?.textContent;
const sheet = () => screen.getByRole('dialog');
const open = (of: OrderRow) => {
    show(of);
    fireEvent.click(row());
};
const press = (name: string) =>
    fireEvent.click(within(sheet()).getByRole('button', { name }));
const title = () =>
    within(sheet()).getAllByRole('heading', { level: 3 })[0].textContent;
const page = (of: OrderRow, steps: OrderStep[] = []) =>
    render(
        <OrderPage
            order={of}
            sale={
                {
                    lines: [],
                    voids: [],
                    payments: [],
                    photo_changes: [],
                    total: {},
                } as never as Sale
            }
            steps={steps}
            till={till}
            shop_id="s1"
            time_zone="Asia/Manila"
            can_mark
            server_now_ms={NOW}
        />,
    );
const bought = (within_: HTMLElement) =>
    [
        ...within(within_)
            .getByRole('list', { name: 'Bought' })
            .querySelectorAll('li > div'),
    ].map((e) => e.textContent);

const HOT_AND_WASH = [
    run('washer', 1, 'Hot wash'),
    run('washer', 2, 'Wash'),
    run('dryer', 1, 'Dry'),
    run('dryer', 2, 'Dry'),
];
const FULL_AND_HOT = [
    sold('washer', 'Wash', 1, full()),
    sold('product', 'Surf', 2, full()),
    sold('washer', 'Hot wash'),
    sold('service', 'Folding'),
];
const FULL_AND_HOT_TEXT = [
    'Full× 1',
    'Wash× 1',
    'Surf× 2',
    'Hot wash× 1',
    'Folding× 1',
];

beforeEach(() => void vi.useFakeTimers({ now: NOW }));

afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('the list', () => {
    it('f018 AS7-7 names the washes and dries still to do under the name', () => {
        show(
            order([
                run('washer', 1, 'Hot wash'),
                run('dryer', 1, 'Dry'),
                run('dryer', 2, 'Dry'),
            ]),
        );

        expect(names()).toBe('Hot wash, 2 × Dry');
        expect(
            screen.getByRole('button', {
                name: 'Order 27, Ana, to wash, Hot wash, 2 × Dry, waiting 25 minutes',
            }),
        ).toBeTruthy();
    });

    it('f018 AS7-7 keeps the names to two lines and says how many more there are', () => {
        show(
            order(
                [
                    'Hot wash',
                    'Delicate wash',
                    'Blanket wash',
                    'Wash',
                    'Super wash',
                ].map((item, i) => run('washer', i + 1, item)),
            ),
        );

        expect(names()).toBe('Hot wash, Delicate wash, Blanket wash');
        expect(row().textContent).toContain('+2 more');
        expect(
            screen.getByRole('button', {
                name: /Blanket wash, Wash, Super wash/,
            }),
        ).toBeTruthy();
    });

    it('f018 AS7-7 names one with a long name whole before it counts the rest', () => {
        const long = 'A wash with a name that is longer than two lines have';
        show(order([run('washer', 1, long), run('dryer', 1, 'Dry')]));

        expect(names()).toBe(long);
        expect(row().textContent).toContain('+1 more');
    });

    it('f018 AS7-7 names a run in a machine, and apart from it what still waits', () => {
        show(
            order(
                [
                    run('washer', 1, 'Hot wash', inWasher1),
                    run('dryer', 1, 'Dry'),
                ],
                { stage: 'washing' },
            ),
        );

        expect(names()).toBe('Dry');
        expect(row().textContent).toContain('Hot wash in Washer 1, running');
    });

    it('f018 AS7-7 has no line of names when nothing waits', () => {
        show(order([run('washer', 1, 'Wash', { state: 'out' })]));
        expect(names()).toBeUndefined();
    });
});

describe('an order', () => {
    it('f018 AS7-7 lists all that was bought in its sheet, without amounts', () => {
        open(order(HOT_AND_WASH, { items: FULL_AND_HOT }));

        expect(bought(sheet())).toEqual(FULL_AND_HOT_TEXT);
        expect(sheet().textContent).not.toContain('₱');
    });

    it('f018 AS7-7 adds up the things of two of one package', () => {
        const items = [
            sold('washer', 'Wash', 2, full(1, 2)),
            sold('product', 'Surf', 2, full(1, 2)),
            sold('washer', 'Wash', 1, full(3)),
            sold('product', 'Ariel', 1, full(3)),
        ];
        open(order(HOT_AND_WASH, { items }));

        expect(bought(sheet())).toEqual([
            'Full× 3',
            'Wash× 3',
            'Surf× 2',
            'Ariel× 1',
        ]);
    });

    it('f018 AS7-7 lists the same on its page', () => {
        page(order(HOT_AND_WASH, { items: FULL_AND_HOT }));

        expect(bought(document.body)).toEqual(FULL_AND_HOT_TEXT);
    });

    it('f018 AS7-7 gives each load its names, and its buttons are read with them', () => {
        open(
            order(
                [
                    run('washer', 1, 'Hot wash', inWasher1),
                    ...HOT_AND_WASH.slice(1),
                ],
                { stage: 'washing' },
            ),
        );
        const load = (no: number) =>
            sheet().querySelector(`[data-load="${no}"]`)!.textContent;

        expect(load(1)).toContain('Load 1 · Hot wash, Dry');
        expect(load(1)).toContain('Hot wash in Washer 1');
        expect(load(2)).toContain('Load 2 · Wash, Dry');
        expect(load(2)).toContain('Waiting');

        for (const name of [
            'Taken out, Hot wash, load 1',
            'Put in a dryer, Dry, load 1',
            'Put in a washer, Wash, load 2',
            'Not done, Wash, load 2',
        ]) {
            expect(within(sheet()).getByRole('button', { name })).toBeTruthy();
        }
    });

    it('f018 AS7-7 reads the buttons of a single load without its number', () => {
        open(order([run('washer', 1, 'Hot wash'), run('dryer', 1, 'Dry')]));

        press('Not done, Hot wash');
        expect(
            within(sheet()).getByRole('textbox', {
                name: 'Why is Hot wash not done?',
            }),
        ).toBeTruthy();
    });

    it('f018 AS7-7 asks by name about what nobody marked', () => {
        open(order(HOT_AND_WASH));
        press('Packed');

        expect(title()).toBe('Which washer was Hot wash in?');
        press('It was not washed');
        expect(title()).toBe('Hot wash was not washed');
    });

    it('f018 AS7-7 numbers what it asks about when the name is there more than once', () => {
        open(order(HOT_AND_WASH.slice(2)));
        press('Packed');

        expect(title()).toBe('Which dryer was Dry 1 in?');
    });
});

describe('the steps on the page', () => {
    const put = (kind: RunRow['kind'], no: number) =>
        ({
            id: `${kind}${no}`,
            step: 'put_in',
            run: { kind, no },
            machine: 'Washer 1',
            running: null,
            undoes: null,
            reason: null,
            by: 'jun',
            device: null,
            ts_ms: NOW,
            arrived_ms: NOW,
            late: false,
            time_certain: true,
            outcome: 'stands',
        }) as OrderStep;

    it('f018 AS7-7 say the name, with its number only when it is there more than once', () => {
        page(order(HOT_AND_WASH), [
            put('washer', 1),
            put('washer', 2),
            put('dryer', 2),
        ]);
        const table = screen.getByRole('table', { name: 'Steps' }).textContent;

        expect(table).toContain('Hot wash put in Washer 1');
        expect(table).toContain('Wash put in Washer 1');
        expect(table).toContain('Dry 2 put in Washer 1');
    });
});
