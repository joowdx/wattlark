import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Queue from '@/pages/Queue/Index';
import Unpaid from '@/pages/Queue/Unpaid';
import type {
    OrderRow,
    Queue as OwnQueue,
    RunRow,
    ServicePhoto,
    StepSent,
} from '@/types';
import {
    afterRelease,
    bought,
    loadsNow,
    partOf,
    pairsOf,
    PHOTO_LIMIT,
    queueOf,
    SERVICES,
    servicesAt,
    SHOES,
    thingNow,
} from './queueRows';

// Laundry and services beside each other in the owner's queue (021 US4, contracts/owner-web.md).

type Posted = {
    url: string;
    body: { after: string | null; steps: StepSent[] };
};
const page = vi.hoisted(() => ({
    url: '/shops/s1/queue',
    posted: [] as unknown[],
    replaced: [] as { url: string }[],
    asked: [] as { only?: string[] }[],
}));

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        url: page.url,
        flash: {},
        props: {
            currentShop: { id: 's1', time_zone: 'Asia/Manila' },
            labels: { statuses: {} },
        },
    }),
    router: {
        post: (url: string, body: object) => page.posted.push({ url, body }),
        reload: (visit: { only?: string[] }) => page.asked.push(visit),
        replace: (to: { url: string }) => page.replaced.push(to),
    },
    Link: ({ children, ...rest }: React.ComponentProps<'a'>) => (
        <a {...rest}>{children}</a>
    ),
    Form: ({ children }: { children: (s: object) => React.ReactNode }) => (
        <form>{children({ errors: {}, processing: false })}</form>
    ),
}));

/** Jan 15, 2:05 PM in Manila. */
const NOW = Date.UTC(2026, 0, 15, 6, 5);
const MIN = 60_000;
const DAY = 24 * 60 * MIN;

const run = (kind: RunRow['kind'], state: RunRow['state']): RunRow => ({
    kind,
    no: 1,
    item: kind === 'washer' ? 'Wash' : 'Dry',
    state,
    machine: null,
    put_in_ms: null,
    finished_ms: null,
    again: false,
    old_run_until_ms: null,
    reason: null,
});
const photo = (id: string): ServicePhoto => ({
    id,
    piece: 1,
    sha256: 'a'.repeat(64),
    taken_ms: NOW - 60 * MIN,
    time_certain: true,
    state: 'here',
    erased_ms: null,
});
const shoes = (photos: ServicePhoto[] = []) =>
    bought('service', 'Shoe cleaning', {
        tracked: true,
        queue_id: SERVICES.id,
        icon: 'stars',
        colour: 12,
        photos,
    });
const base = {
    name: null,
    since_ms: NOW - 25 * MIN,
    sold_ms: NOW - 60 * MIN,
    last_entry: 'e1',
    runs: [],
    void: null,
    owed: null,
    released: null,
};
const SINCE = NOW - 25 * MIN;
const services = (
    number: number,
    stage: OrderRow['stage'],
    more: Partial<OrderRow> = {},
): OrderRow => ({
    ...base,
    id: `o${number}`,
    number,
    stage,
    laundry: null,
    queues: [servicesAt(stage, SINCE)],
    releases: [],
    items: [shoes()],
    ...more,
});
const laundry = (
    number: number,
    stage: OrderRow['stage'],
    more: Partial<OrderRow> = {},
): OrderRow => {
    const runs = [run('washer', stage === 'to_wash' ? 'waiting' : 'out')];

    return {
        ...base,
        id: `o${number}`,
        number,
        stage,
        laundry: {
            stage,
            since_ms: SINCE,
            undoes_next: null,
            loads: loadsNow(runs),
        },
        queues: [],
        releases: [],
        items: [bought('washer', 'Wash')],
        runs,
        ...more,
    };
};
const both = (
    number: number,
    [ofLaundry, ofServices]: [OrderRow['stage'], OrderRow['stage']],
    more: Partial<OrderRow> = {},
) =>
    laundry(number, ofLaundry, {
        queues: [servicesAt(ofServices, SINCE, {}, 2)],
        items: [bought('washer', 'Wash'), { ...shoes(), line: 2 }],
        ...more,
    });
const released = (order: OrderRow, ms: number) =>
    afterRelease(order, { ms, by: 'ana' });

type Shown = {
    today?: OrderRow[];
    back?: OrderRow[];
    queues?: OwnQueue[];
};
const queue = (
    orders: OrderRow[],
    { today = [], back, queues = [SERVICES] }: Shown = {},
) => (
    <Queue
        orders={orders}
        released_today={today}
        queues={queues}
        released={back}
        to_check={[]}
        items={[]}
        families={[]}
        photo_limit={PHOTO_LIMIT}
        machines={[]}
        till={{ open_shift: null, methods: [] }}
        server_now_ms={NOW}
    />
);
const row = (number: number) =>
    document.querySelector<HTMLElement>(`[data-order="${number}"]`)!;
const rows = () =>
    [...document.querySelectorAll('[data-order]')].map((r) =>
        Number(r.getAttribute('data-order')),
    );
const headings = () =>
    screen.getAllByRole('heading', { level: 2 }).map((h) => h.textContent);
const tab = (name: RegExp) => screen.getByRole('tab', { name });
const choose = (name: RegExp) => fireEvent.mouseDown(tab(name), { button: 0 });
const button = (name: string) => screen.getByRole('button', { name });
const search = (text: string) =>
    fireEvent.change(screen.getByLabelText('Number or name'), {
        target: { value: text },
    });
const sheet = () => screen.getByRole('dialog');
const last = () => page.posted.at(-1) as Posted;

beforeEach(() => {
    vi.useFakeTimers({ now: NOW });
    page.url = '/shops/s1/queue';
    page.posted = [];
    page.replaced = [];
    page.asked = [];
});
afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('laundry and services', () => {
    it('f021 AS4-3 has an order with both in both, counted in each and once in a list', () => {
        const orders = [
            laundry(24, 'to_wash'),
            both(26, ['drying', 'to_do']),
            services(27, 'in_progress'),
        ];
        render(queue(orders));

        expect(tab(/Laundry/).textContent).toBe('Laundry 2');
        expect(tab(/Services/).textContent).toBe('Services 2');
        expect(rows()).toEqual([24, 26]);
        expect(row(26).textContent).toContain('Services · To do');

        choose(/Services/);
        expect(rows()).toEqual([26, 27]);
        expect(headings()).toEqual([
            'To do 1',
            'In progress 1',
            'Released today 0',
        ]);
        expect(row(26).textContent).toContain('Laundry · Drying');
        expect(row(27).textContent).not.toContain('Laundry');
        expect(page.replaced.at(-1)?.url).toBe('/shops/s1/queue?in=services');
    });

    it('f021 AS4-3 opens on the part that the address names', () => {
        page.url = '/shops/s1/queue?in=services';
        render(queue([both(26, ['to_wash', 'to_do']), laundry(24, 'to_wash')]));

        expect(rows()).toEqual([26]);
    });

    it('f021 AS4-3 the opened order says how far each part is', () => {
        render(queue([both(26, ['drying', 'to_do'])]));
        fireEvent.click(row(26));

        expect(sheet().textContent).toContain('Laundry: Drying');
        expect(sheet().textContent).toContain('Services: To do');
        expect(
            within(sheet()).getByRole('button', { name: 'Start' }),
        ).toBeTruthy();
    });

    it('f021 AS4-5 a row has the first photo of the service, or its picture when there is none', () => {
        page.url = '/shops/s1/queue?in=services';
        render(
            queue([
                services(26, 'to_do', {
                    items: [shoes([photo('p1'), photo('p2')])],
                }),
                services(27, 'to_do'),
                services(28, 'to_do', {
                    items: [shoes([{ ...photo('p3'), state: 'erased' }])],
                }),
            ]),
        );

        expect(row(26).querySelector('img')?.getAttribute('src')).toContain(
            'p1',
        );
        expect(row(26).querySelectorAll('img')).toHaveLength(1);

        for (const number of [27, 28]) {
            expect(row(number).querySelector('img')).toBeNull();
            expect(row(number).querySelector('svg')).toBeTruthy();
        }
    });

    it('f021 AS4-5 the opened order has the photos below their service', () => {
        render(
            queue([
                both(26, ['to_wash', 'to_do'], {
                    items: [
                        bought('washer', 'Wash'),
                        { ...shoes([photo('p1'), photo('p2')]), line: 2 },
                    ],
                }),
            ]),
        );
        fireEvent.click(row(26));

        expect(
            within(sheet())
                .getAllByRole('button', { name: /photo \d of/ })
                .map((b) => b.getAttribute('aria-label')),
        ).toEqual([
            expect.stringContaining('photo 1 of 2, Shoe cleaning'),
            expect.stringContaining('photo 2 of 2, Shoe cleaning'),
        ]);
    });

    it('f021 AS5-1 a photo of a sale whose time is not certain says so in the order too', () => {
        const uncertain = { ...photo('p1'), time_certain: false };
        const order = services(27, 'to_do', {
            items: [shoes([uncertain])],
        });
        render(queue([order]));
        choose(/^Services/);
        fireEvent.click(row(27));
        fireEvent.click(
            within(sheet()).getByRole('button', { name: /photo 1 of 1/ }),
        );
        expect(screen.getByText('Time not certain')).toBeTruthy();
    });
});

describe('the steps of a service', () => {
    beforeEach(() => {
        page.url = '/shops/s1/queue?in=services';
    });

    it('f021 AS4-2 is started, finished and released from its row', () => {
        render(
            queue([
                services(26, 'to_do'),
                services(27, 'in_progress'),
                services(28, 'ready'),
            ]),
        );

        for (const [name, step] of [
            ['Start, order 26', 'started'],
            ['Done, order 27', 'finished'],
            ['Release, order 28', 'released'],
        ]) {
            fireEvent.click(button(name));
            expect(last().body).toMatchObject({
                after: 'e1',
                steps: [{ step }],
            });
        }
    });

    it('f021 AS4-7 a release of an unpaid order asks for the payment first', () => {
        render(
            queue([
                services(28, 'ready', {
                    owed: { minor: 25_000, text: '₱250.00' },
                }),
            ]),
        );
        fireEvent.click(button('Release, order 28'));

        expect(page.posted).toEqual([]);
        expect(sheet().textContent).toContain('₱250.00');
    });

    it('f021 AS4-4 a release while the laundry is not ready lets the owner choose', () => {
        render(queue([both(26, ['to_wash', 'ready'])]));
        fireEvent.click(button('Release, order 26'));

        const ticks = within(sheet()).getAllByRole('checkbox');
        expect(ticks.map((t) => t.getAttribute('aria-checked'))).toEqual([
            'false',
            'false',
            'true',
            'true',
        ]);
        expect(page.posted).toEqual([]);
    });

    it.each([
        [services(26, 'to_do'), 'Not ready: Shoe cleaning (To do)'],
        [
            both(26, ['to_wash', 'in_progress']),
            'Not ready: Load (To wash), Shoe cleaning (In progress)',
        ],
        [both(26, ['to_fold', 'ready']), 'Not ready: Load (To fold and pack)'],
    ])('f021 AS4-4 an early release names what is not ready', (order, said) => {
        render(queue([order]));
        fireEvent.click(row(26));
        fireEvent.click(
            within(sheet()).getByRole('button', { name: 'Release' }),
        );
        const load = within(sheet()).queryByRole('checkbox', {
            name: /^Load/,
            checked: false,
        });

        if (load) {
            fireEvent.click(load);
        }

        const all = within(sheet()).queryByRole('button', {
            name: 'Release all',
        });

        if (all) {
            fireEvent.click(all);
        }

        expect(
            within(sheet()).getByRole('heading', { level: 3 }).textContent,
        ).toBe(said);
    });

    it('f021 AS4-2 takes back the last step of either part', () => {
        render(
            queue([
                both(26, ['to_dry', 'in_progress'], {
                    laundry: {
                        stage: 'to_dry',
                        since_ms: SINCE,
                        undoes_next: 'e7',
                        loads: loadsNow([run('washer', 'out')]),
                    },
                    queues: [
                        servicesAt(
                            'in_progress',
                            SINCE,
                            { undoes_next: 'e8', step_name: 'In progress' },
                            2,
                        ),
                    ],
                }),
            ]),
        );
        fireEvent.click(row(26));
        fireEvent.click(
            within(sheet()).getByRole('button', {
                name: 'Undo In progress',
            }),
        );

        expect(last().body.steps).toEqual([
            { step: 'undo', undoes: 'e8', things: [{ line: 2, piece: 1 }] },
        ]);
        expect(
            within(sheet()).getByRole('button', {
                name: 'Undo last laundry step',
            }),
        ).toBeTruthy();
    });
});

describe('a shop without a tracked service', () => {
    it('f021 AS4-9 has no choice and the stages as before', () => {
        page.url = '/shops/s1/queue?in=services';
        render(queue([laundry(24, 'to_wash')], { queues: [] }));

        expect(screen.queryByRole('tab')).toBeNull();
        expect(headings()).toEqual(['To wash 1', 'Released today 0']);
        expect(rows()).toEqual([24]);
    });

    it('f028 AS3-1 finds an order without saying that it is in Laundry', () => {
        const unused = { ...SERVICES, has_services: false };
        render(queue([laundry(24, 'to_wash')], { queues: [unused] }));
        search('24');

        expect(rows()).toEqual([24]);
        expect(row(24).textContent).not.toContain('Laundry');
    });
});

describe('released', () => {
    const today = [
        released(laundry(20, 'ready'), NOW - 90 * MIN),
        released(laundry(22, 'ready'), NOW - 5 * MIN),
        released(services(21, 'ready'), NOW - 30 * MIN),
    ];

    it('f021 AS4-10 is the last group, the last one first, with when and by whom', () => {
        render(queue([laundry(24, 'to_wash')], { today }));

        expect(headings()).toEqual(['To wash 1', 'Released today 2']);
        expect(rows()).toEqual([24, 22, 20]);
        expect(row(22).textContent).toContain('2:00 PM, by ana');

        choose(/Services/);
        expect(rows()).toEqual([21]);
    });

    it('f021 AS4-10 says when nothing was released today', () => {
        render(queue([]));

        expect(screen.getByText('Nothing released today.')).toBeTruthy();
        expect(screen.getByText('Nothing is waiting in Laundry.')).toBeTruthy();
    });

    it('f021 AS4-11 asks again when a step took the last 30 days away', () => {
        const { rerender } = render(queue([], { today }));
        fireEvent.click(button('Show earlier'));
        rerender(queue([], { today, back: today }));
        page.asked = [];

        rerender(queue([], { today }));
        expect(page.asked).toEqual([
            expect.objectContaining({ only: ['released'] }),
        ]);
    });

    it('f021 AS4-11 shows the last 30 days by day when asked', () => {
        const { rerender } = render(queue([], { today }));
        fireEvent.click(button('Show earlier'));
        expect(page.asked.some(({ only }) => only?.includes('released'))).toBe(
            true,
        );

        rerender(
            queue([], {
                today,
                back: [released(laundry(12, 'ready'), NOW - DAY), ...today],
            }),
        );
        expect(rows()).toEqual([22, 20, 12]);
        expect(
            screen
                .getAllByRole('heading', { level: 3 })
                .map((h) => h.textContent),
        ).toEqual(['Today', expect.stringContaining('Jan 14')]);
        expect(
            screen.queryByRole('button', { name: 'Show earlier' }),
        ).toBeNull();
    });

    it('f021 AS4-12 a released order can be taken back from there', () => {
        page.url = '/shops/s1/queue?in=services';
        render(
            queue([], {
                today: [afterRelease(services(21, 'ready'), { id: 'e9' })],
            }),
        );
        fireEvent.click(row(21));
        fireEvent.click(
            within(sheet()).getByRole('button', { name: 'Not released' }),
        );
        fireEvent.change(within(sheet()).getByRole('textbox'), {
            target: { value: 'Wrong bag' },
        });
        fireEvent.click(
            within(sheet()).getByRole('button', {
                name: 'Put back in the queue',
            }),
        );

        expect(last().body.steps).toEqual([
            { step: 'undo', undoes: 'e9', reason: 'Wrong bag' },
        ]);
    });
});

describe('the search', () => {
    it('f021 FR-022 looks in both parts and in Released, and says which', () => {
        render(
            queue(
                [
                    services(31, 'to_do', { name: 'Ana' }),
                    both(32, ['to_wash', 'to_do'], { name: 'Ana' }),
                    laundry(33, 'to_wash', { name: 'Ana' }),
                ],
                {
                    back: [
                        released(
                            services(12, 'ready', { name: 'Ana' }),
                            NOW - DAY,
                        ),
                    ],
                },
            ),
        );
        search('ana');

        expect(rows().toSorted()).toEqual([12, 31, 32, 33]);
        expect(row(31).textContent).toContain('Services');
        expect(row(32).textContent).toContain('Laundry and Services');
        expect(row(33).textContent).toContain('Laundry');
        expect(row(12).textContent).toContain('Released');
    });
});

describe('Not paid', () => {
    it.each([
        [services(31, 'in_progress'), 'In progress'],
        [both(32, ['drying', 'to_do']), 'Drying. Services: To do'],
        [laundry(33, 'to_dry'), 'To dry'],
    ])('f021 AS4-7 says where an order is', (order, where) => {
        const owed = { minor: 100, text: '₱1.00' };
        render(
            <Unpaid
                orders={[{ ...order, owed, sold_by: 'jun' }]}
                total={owed}
                till={{ open_shift: null, methods: [] }}
                queues={[SERVICES]}
                server_now_ms={NOW}
            />,
        );

        expect(screen.getAllByText(where).length).toBeGreaterThan(0);
    });
});

describe('the queues of the owner', () => {
    const LONG = 'Repair of bags, belts and wallets with a zip';
    const REPAIR = queueOf('q2', LONG, ['To do'], { place: 0 });
    const pairs = (number: number, steps: string[]) =>
        pairsOf(number, steps, SINCE);
    const inGroup = (id: string) =>
        [...document.querySelectorAll(`[data-stage="${id}"] [data-order]`)].map(
            (r) => r.textContent,
        );
    const tabs = () => screen.getAllByRole('tab').map((t) => t.textContent);

    it('f028 AS3-1 have a tab each, after Laundry and in their order', () => {
        const unused = {
            ...queueOf('q3', 'Bags', ['To do']),
            has_services: false,
        };
        render(
            queue([pairs(27, ['q1-0'])], { queues: [SHOES, unused, REPAIR] }),
        );

        expect(tabs()).toEqual(['Laundry 0', `${LONG} 0`, 'Shoes 1']);
        choose(/^Shoes/);
        expect(rows()).toEqual([27]);
        expect(page.replaced.at(-1)?.url).toBe('/shops/s1/queue?in=q1');
    });

    it('f028 AS3-1 has a tab for a queue without services as long as an order is in it', () => {
        const left = { ...SHOES, has_services: false };
        const { rerender } = render(
            queue([pairs(27, ['q1-0'])], { queues: [left, REPAIR] }),
        );
        choose(/^Shoes/);
        rerender(queue([laundry(24, 'to_wash')], { queues: [left, REPAIR] }));

        expect(tabs()).toEqual(['Laundry 1', `${LONG} 0`]);
        expect(rows()).toEqual([24]);

        rerender(queue([laundry(24, 'to_wash')], { queues: [left] }));
        expect(screen.queryByRole('tab')).toBeNull();
        expect(rows()).toEqual([24]);
    });

    it('f028 AS3-8 has an order under each step that something of it is in', () => {
        page.url = '/shops/s1/queue?in=q1';
        render(
            queue([pairs(27, ['q1-0', 'q1-1', 'q1-0'])], { queues: [SHOES] }),
        );

        expect(headings()).toEqual([
            'To do 1',
            'Cleaning 1',
            'Released today 0',
        ]);
        expect(inGroup('q1-0')[0]).toContain('2 of 3: Shoe cleaning 1, 3');
        expect(inGroup('q1-1')[0]).toContain('1 of 3: Shoe cleaning 2');
        expect(tab(/^Shoes/).textContent).toBe('Shoes 1');
    });

    it('f028 AS3-8 a queue without steps of its own goes from To do to Ready', () => {
        page.url = '/shops/s1/queue?in=q2';
        const bag = services(27, 'to_do', {
            queues: [partOf(REPAIR, [thingNow('q2-0')])],
        });
        render(queue([bag], { queues: [REPAIR] }));
        fireEvent.click(button('Done, order 27'));

        expect(headings()[0]).toBe('To do 1');
        expect(last().body.steps).toEqual([
            {
                step: 'finished',
                queue_id: 'q2',
                from_step_id: 'q2-0',
                things: [{ line: 1, piece: 1 }],
            },
        ]);
    });

    it('f028 AS5-2 an order in a step that was removed is in the one before it', () => {
        page.url = '/shops/s1/queue?in=q1';
        const without = {
            ...SHOES,
            steps: SHOES.steps.map((s) =>
                s.id === 'q1-2'
                    ? { ...s, removed_ms: 1, before_id: 'q1-1' }
                    : s,
            ),
        };
        render(queue([pairs(27, ['q1-2'])], { queues: [without] }));

        expect(headings()[0]).toBe('Cleaning 1');
        expect(button('Done, order 27')).toBeTruthy();
    });

    it('f028 AS3-4 an order in three tabs says in each how the others stand', () => {
        const order = both(26, ['drying', 'to_do'], {
            items: [
                bought('washer', 'Wash'),
                bought('service', 'Shoe cleaning', { line: 2 }),
                bought('service', 'Zip', { line: 3 }),
            ],
            queues: [
                partOf(REPAIR, [thingNow('ready', { line: 3, piece: 1 })]),
                partOf(SHOES, [thingNow('q1-1', { line: 2, piece: 1 })]),
            ],
        });
        render(queue([order], { queues: [SHOES, REPAIR] }));

        expect(tabs()).toEqual(['Laundry 1', `${LONG} 1`, 'Shoes 1']);
        expect(row(26).textContent).toContain(`${LONG} · Ready`);
        expect(row(26).textContent).toContain('Shoes · Cleaning');
        choose(/^Shoes/);
        expect(row(26).textContent).toContain('Laundry · Drying');
        expect(row(26).textContent).not.toContain('Shoes ·');
    });
});
