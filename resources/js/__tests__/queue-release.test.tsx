import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Queue from '@/pages/Queue/Index';
import type {
    OrderRow,
    Queue as OwnQueue,
    RunRow,
    StepSent,
    Thing,
} from '@/types';
import {
    afterRelease,
    bought,
    laundryOnly,
    pairsOf,
    PHOTO_LIMIT,
    SHOES,
} from './queueRows';
import type { LaundryRow } from './queueRows';

// Releasing an order and finding it again (014 US3, contracts/owner-web.md and app-ui.md
// "Release").

type Posted = {
    body: { after: string | null; steps: StepSent[] };
    visit: { onSuccess: () => void; onFinish: () => void };
};
const page = vi.hoisted(() => ({
    url: '/shops/s1/queue',
    posted: [] as unknown[],
    asked: [] as { only: string[] }[],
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
        post: (url: string, body: object, visit: { onStart: () => void }) => {
            page.posted.push({ url, body, visit });
            visit.onStart();
        },
        reload: (options: { only: string[] }) => page.asked.push(options),
        replace: vi.fn(),
    },
    Link: ({ href, children }: { href: string; children: ReactNode }) => (
        <a href={href}>{children}</a>
    ),
    Form: () => null,
}));

/** Jan 15, 2:05 PM in Manila. */
const NOW = Date.UTC(2026, 0, 15, 6, 5);
const DAY = 86_400_000;

const run = (kind: RunRow['kind'], no: number, state: RunRow['state']) => ({
    kind,
    no,
    item: kind === 'washer' ? 'Wash' : 'Dry',
    state,
    machine: null,
    put_in_ms: null,
    finished_ms: null,
    again: false,
    old_run_until_ms: null,
    reason: null,
});
const order = (number: number, more: Partial<LaundryRow> = {}): OrderRow =>
    laundryOnly({
        id: `o${number}`,
        number,
        name: null,
        stage: 'to_dry',
        since_ms: NOW,
        sold_ms: NOW - DAY,
        last_entry: 'e9',
        undoes_next: 'e9',
        items: [bought('washer', 'Wash'), bought('dryer', 'Dry')],
        runs: [run('washer', 1, 'out'), run('dryer', 1, 'waiting')],
        void: null,
        owed: null,
        released: null,
        ...more,
    });
const released = (number: number, more: Partial<OrderRow> = {}) =>
    order(number, {
        stage: 'released',
        released: {
            ms: more.since_ms ?? NOW,
            by: 'ana',
            device: null,
            early: false,
            reason: null,
        },
        ...more,
    });

const queue = (
    orders: OrderRow[],
    back?: OrderRow[],
    queues: OwnQueue[] = [],
) => (
    <Queue
        released_today={[]}
        queues={queues}
        to_check={[]}
        items={[]}
        families={[]}
        photo_limit={PHOTO_LIMIT}
        orders={orders}
        released={back}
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
const sheet = () => screen.getByRole('dialog');
const press = (name: string) =>
    fireEvent.click(within(sheet()).getByRole('button', { name }));
const write = (text: string) =>
    fireEvent.change(within(sheet()).getByRole('textbox'), {
        target: { value: text },
    });
const search = (text: string) =>
    fireEvent.change(screen.getByLabelText('Number or name'), {
        target: { value: text },
    });
const last = () => page.posted.at(-1) as Posted;

beforeEach(() => {
    vi.useFakeTimers({ now: NOW });
    page.url = '/shops/s1/queue';
    page.posted.length = 0;
    page.asked.length = 0;
});

afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('a release', () => {
    it('f014 AS3-1 of a ready order takes one press', () => {
        render(queue([order(27, { stage: 'ready' })]));
        fireEvent.click(row(27));
        press('Release');

        expect(last().body).toMatchObject({
            after: 'e9',
            steps: [{ step: 'released' }],
        });
    });

    it('f014 AS3-3 says what is not done and asks why', () => {
        const runs = [
            run('washer', 1, 'out'),
            run('washer', 2, 'waiting'),
            run('dryer', 1, 'waiting'),
            run('dryer', 2, 'waiting'),
        ];
        render(queue([order(27, { runs })]));
        fireEvent.click(row(27));
        press('Release');
        expect(within(sheet()).getAllByRole('checkbox')).toHaveLength(3);
        press('Release all');

        expect(sheet().textContent).toContain(
            'Not ready: Load 1 (To dry), Load 2 (To wash)',
        );
        press('Release anyway');
        expect(sheet().textContent).toContain('A reason is needed.');
        expect(page.posted).toHaveLength(0);
        write('Taken home wet');
        press('Release anyway');
        expect(last().body.steps).toEqual([
            { step: 'released', reason: 'Taken home wet' },
        ]);
    });

    it('f014 AS3-3 asks why when everything is done and nothing is packed', () => {
        const runs = [run('washer', 1, 'out')];
        render(queue([order(27, { stage: 'to_fold', runs })]));
        fireEvent.click(row(27));
        press('Release');

        expect(sheet().textContent).toContain(
            'Not ready: Load (To fold and pack)',
        );
    });

    it('f014 AS3-6 made on another device shows when and by whom', () => {
        const { rerender } = render(queue([order(27)]));
        fireEvent.click(row(27));
        rerender(queue([]));
        expect(page.asked.map((a) => a.only)).toEqual([['released']]);

        rerender(queue([], [released(27)]));
        expect(sheet().textContent).toContain(
            'Released today, 2:05 PM, by ana.',
        );
        expect(
            within(sheet()).queryByRole('button', { name: /^Release/ }),
        ).toBeNull();
    });

    it('f014 AS3-6 is looked for again when the released orders were read before', () => {
        const back = [released(12)];
        const { rerender } = render(queue([order(27)], back));
        fireEvent.click(row(27));
        expect(page.asked).toHaveLength(0);
        rerender(queue([], back));

        expect(page.asked.map((a) => a.only)).toEqual([['released']]);
    });

    it('f014 AS3-3 a reason that is not sent yet is not thrown away unasked', () => {
        render(queue([order(27)]));
        fireEvent.click(row(27));
        press('Release');
        write('Taken home wet');
        fireEvent.click(screen.getAllByRole('button', { name: 'Close' })[0]);

        expect(screen.getByText('Throw away your changes?')).toBeTruthy();
    });

    it('f014 AS3-1 closes the order here', () => {
        const { rerender } = render(queue([order(27, { stage: 'ready' })]));
        fireEvent.click(row(27));
        press('Release');
        rerender(queue([]));
        act(() => {
            last().visit.onSuccess();
            last().visit.onFinish();
        });
        rerender(queue([], [released(27)]));

        expect(screen.queryByRole('dialog')).toBeNull();
    });
});

describe('a released order', () => {
    it('f014 AS3-4 says what was not done and why', () => {
        page.url = '/shops/s1/queue?order=o27';
        const gone = released(27, {
            runs: [run('washer', 1, 'out'), run('dryer', 1, 'not_done')],
            released: {
                ms: NOW - DAY,
                by: 'ana',
                device: null,
                early: true,
                reason: 'Taken home wet',
            },
        });
        render(queue([], [gone]));

        expect(sheet().textContent).toContain(
            'Released Jan 14, 2:05 PM, by ana.',
        );
        expect(sheet().textContent).toContain('Reason: Taken home wet');
        expect(sheet().textContent).toContain('Not done: Dry.');
    });

    it('f014 AS3-5 goes back to the queue for a reason', () => {
        page.url = '/shops/s1/queue?order=o27';
        render(queue([], [released(27)]));
        press('Not released');
        press('Put back in the queue');
        expect(sheet().textContent).toContain('A reason is needed.');
        write('Wrong bag');
        press('Put back in the queue');

        expect(last().body).toMatchObject({
            after: 'e9',
            steps: [{ step: 'undo', undoes: 'e9', reason: 'Wrong bag' }],
        });
    });
});

describe('the search', () => {
    const orders = [
        order(27, { name: 'Mrs. Reyes' }),
        order(24, { name: 'Ben' }),
    ];
    const back = [
        released(12, { name: 'Ana Reyes', since_ms: NOW - DAY }),
        released(20, { name: 'Rey', since_ms: NOW }),
        released(3, { name: 'Carl' }),
    ];

    it('f014 AS3-2 finds a number and a part of a name, released orders too', () => {
        const { rerender } = render(queue(orders));
        expect(rows()).toEqual([27, 24]);
        expect(page.asked).toHaveLength(0);

        search('rey');
        expect(rows()).toEqual([27]);
        rerender(queue(orders, back));
        expect(rows()).toEqual([27, 20, 12]);
        expect(row(12).textContent).toContain('Released Jan 14, 2:05 PM');
        expect(row(12).querySelector('.sr-only')!.textContent).toBe(
            'Order 12, Ana Reyes, released Jan 14, 2:05 PM, by ana',
        );

        search(' 2');
        expect(rows()).toEqual([27, 24, 20]);
        search('24');
        expect(rows()).toEqual([24]);
        search('nobody');
        expect(rows()).toEqual([]);
        expect(document.body.textContent).toContain('No order found.');
        search('');
        expect(rows()).toEqual([27, 24]);
    });

    it('f014 AS3-5 lists an order put back in the queue once', () => {
        render(queue(orders, [released(24, { name: 'Ben' }), ...back]));
        search('ben');

        expect(rows()).toEqual([24]);
        expect(row(24).textContent).not.toContain('Released');
    });

    it('f014 FR-020 sends nothing of what is typed', () => {
        render(queue(orders));
        search('r');
        search('rey');

        expect(page.posted).toHaveLength(0);
        expect(page.asked).toHaveLength(1);
        expect(page.asked[0].only).toEqual(['released']);
        expect(JSON.stringify(page.asked)).not.toContain('rey');
    });

    it('f014 AS3-2 says so while the released orders are not there yet', () => {
        render(queue(orders));
        search('nobody');

        expect(document.body.textContent).toContain(
            'Looking in the released orders…',
        );
    });
});

describe('a release of some', () => {
    const shoe = (piece: number): Thing => ({ line: 1, piece });
    const pairs = (steps: string[], more: Partial<OrderRow> = {}) =>
        pairsOf(17, steps, NOW, more);
    /** Two loads that are packed, and pairs of shoes. */
    const withLaundry = (steps: string[], more: Partial<LaundryRow> = {}) => {
        const { laundry, runs, items } = order(17, {
            stage: 'ready',
            runs: [run('washer', 1, 'out'), run('washer', 2, 'out')],
            items: [bought('washer', 'Wash', { line: 2, quantity: 2 })],
            ...more,
        });
        const shoes = pairs(steps);

        return { ...shoes, laundry, runs, items: [...items, ...shoes.items] };
    };
    const show = (of: OrderRow) => {
        page.url = '/shops/s1/queue?order=o17';

        return render(queue([of], undefined, [SHOES]));
    };
    const ticks = () =>
        within(sheet())
            .getAllByRole('checkbox')
            .map((box) => [
                box.getAttribute('aria-label') ??
                    box.closest('label')!.textContent,
                box.getAttribute('aria-checked'),
            ]);
    const tick = (name: RegExp) =>
        fireEvent.click(within(sheet()).getByRole('checkbox', { name }));

    it('f028 AS4-1 of an order that is all ready takes one tap, for every queue', () => {
        show(withLaundry(['ready', 'ready']));
        press('Release');

        expect(last().body.steps).toEqual([{ step: 'released' }]);
    });

    it('f028 AS4-2 shows each thing left by queue with its step, to tick one or a whole queue', () => {
        show(withLaundry(['q1-0', 'ready']));
        press('Release some');

        expect(ticks()).toEqual([
            ['All of Laundry', 'false'],
            ['Load 1WashReady', 'false'],
            ['Load 2WashReady', 'false'],
            ['All of Shoes', 'false'],
            ['Shoe cleaning 1To do', 'false'],
            ['Shoe cleaning 2Ready', 'false'],
        ]);
        tick(/^All of Laundry/);
        tick(/^Shoe cleaning 2/);
        press('Release 3 of 4');
        expect(last().body.steps).toEqual([
            {
                step: 'released',
                things: [
                    { run: 'washer', no: 1 },
                    { run: 'washer', no: 2 },
                    shoe(2),
                ],
            },
        ]);
    });

    it('f028 AS4-3 AS4-10 what is ready is ticked, and goes without a reason', () => {
        show(pairs(['ready', 'q1-1', 'q1-1']));
        press('Release');

        expect(ticks().map(([, on]) => on)).toEqual([
            'mixed',
            'true',
            'false',
            'false',
        ]);
        press('Release 1 of 3');
        expect(last().body.steps).toEqual([
            { step: 'released', things: [shoe(1)] },
        ]);
    });

    it('f028 AS4-4 what is out says when and by whom, and the rest goes on', () => {
        const of = afterRelease(pairs(['ready', 'q1-1', 'q1-0']), {
            ms: NOW,
            by: 'ana',
            things: [shoe(1)],
        });
        page.url = '/shops/s1/queue?in=q1';
        render(queue([of], undefined, [SHOES]));
        expect(row(17).textContent).toContain('1 of 3 released');
        fireEvent.click(row(17));

        const [first, second] = within(
            within(sheet()).getByRole('list', { name: 'In Shoes' }),
        ).getAllByRole('listitem');
        expect(first.textContent).toContain('Released today, 2:05 PM, by ana');
        expect(within(first).queryByRole('button')).toBeNull();
        expect(within(second).getByText('Drying')).toBeTruthy();
    });

    it('f028 AS4-6 is under Released in the one part and in its stage in the other', () => {
        const of = afterRelease(withLaundry(['ready'], { stage: 'to_fold' }), {
            ms: NOW,
            by: 'ana',
            things: [shoe(1)],
        });
        page.url = '/shops/s1/queue';
        render(queue([of], undefined, [SHOES]));
        expect(row(17).textContent).toContain('Shoes released');

        const tab = screen.getByRole('tab', { name: /^Shoes/ });
        expect(tab.textContent).toBe('Shoes 0');
        fireEvent.mouseDown(tab, { button: 0 });
        expect(
            within(
                screen.getByRole('region', { name: /^Released today/ }),
            ).getByText('Released today, 2:05 PM, by ana'),
        ).toBeTruthy();
        expect(row(17).textContent).toContain('Laundry · To fold and pack');
    });

    it('f028 AS4-7 asks why for what is ticked and not ready, and only about that', () => {
        show(pairs(['ready', 'q1-1', 'q1-2']));
        press('Release some');
        tick(/^Shoe cleaning 1/);
        tick(/^Shoe cleaning 2/);
        press('Release 2 of 3');

        expect(sheet().textContent).toContain(
            'Not ready: Shoe cleaning 2 (Cleaning)',
        );
        expect(sheet().textContent).not.toContain('Shoe cleaning 3');
        write('In a hurry');
        press('Release anyway');
        expect(last().body.steps).toEqual([
            {
                step: 'released',
                things: [shoe(1), shoe(2)],
                reason: 'In a hurry',
            },
        ]);
    });

    it('f028 AS4-8 asks for the payment of the whole order before the list', () => {
        const owed = { minor: 60_000, text: '₱600.00' };
        show(pairs(['ready', 'q1-1'], { owed }));
        press('Release some');
        expect(sheet().textContent).toContain('Not paid ₱600.00.');
        press('Release without payment');
        write('Pays on Friday');
        press('Release without payment');
        expect(page.posted).toHaveLength(0);
        tick(/^Shoe cleaning 1/);
        press('Release 1 of 2');

        expect(last().body.steps).toEqual([
            { step: 'released', things: [shoe(1)], reason: 'Pays on Friday' },
        ]);
    });

    it('f028 AS4-7 sends only what was ticked when a tablet releases one meanwhile', () => {
        const of = pairs(['ready', 'q1-1', 'q1-1']);
        const { rerender } = show(of);
        const now = (order: OrderRow) =>
            rerender(queue([order], undefined, [SHOES]));
        press('Release some');
        tick(/^Shoe cleaning 1/);
        tick(/^Shoe cleaning 2/);
        press('Release 2 of 3');
        write('In a hurry');
        const without1 = afterRelease(of, { id: 'r1', things: [shoe(1)] });
        now(without1);
        press('Release anyway');
        expect(last().body.steps).toEqual([
            { step: 'released', things: [shoe(2)], reason: 'In a hurry' },
        ]);

        now(afterRelease(without1, { id: 'r2', things: [shoe(2)] }));
        expect(ticks().map(([, on]) => on)).toEqual(['false', 'false']);
    });

    it('f028 AS4-8 keeps why it is not paid when it asks why it is not ready', () => {
        const owed = { minor: 60_000, text: '₱600.00' };
        show(pairs(['ready', 'q1-1'], { owed }));
        press('Release some');
        press('Release without payment');
        write('Pays on Friday');
        press('Release without payment');
        tick(/^Shoe cleaning 2/);
        press('Release 1 of 2');

        expect(sheet().textContent).toContain(
            'Not ready: Shoe cleaning 2 (Cleaning). Not paid ₱600.00.',
        );
        const why = within(sheet()).getByRole<HTMLInputElement>('textbox');
        expect(why.value).toBe('Pays on Friday');
        write(`${why.value}, in a hurry`);
        press('Release anyway');
        expect(last().body.steps).toEqual([
            {
                step: 'released',
                things: [shoe(2)],
                reason: 'Pays on Friday, in a hurry',
            },
        ]);
    });

    it.each([
        ['the payment', []],
        ['the reason', ['Release without payment']],
    ])(
        'f028 AS4-8 goes on from %s when a tablet takes the payment',
        (_, presses) => {
            const owed = { minor: 60_000, text: '₱600.00' };
            const paid = (steps: string[]) => {
                const { rerender } = show(pairs(steps, { owed }));
                press('Release');
                presses.forEach(press);
                rerender(queue([pairs(steps)], undefined, [SHOES]));
            };
            paid(['ready', 'q1-1']);
            expect(ticks()).toHaveLength(3);
            cleanup();

            paid(['ready', 'ready']);
            expect(sheet().textContent).not.toContain('undefined');
            press('Release');
            expect(last().body.steps).toEqual([{ step: 'released' }]);
        },
    );

    it('f028 AS4-9 a release is taken back by itself', () => {
        const first = afterRelease(pairs(['ready', 'ready', 'q1-0']), {
            id: 'r1',
            things: [shoe(1)],
        });
        show(afterRelease(first, { id: 'r2', things: [shoe(2)] }));
        press('Not released, Shoe cleaning 1');
        write('Wrong pair');
        press('Put back in the queue');

        expect(last().body.steps).toEqual([
            { step: 'undo', undoes: 'r1', reason: 'Wrong pair' },
        ]);
    });

    it('f028 AS4-11 an order with one thing has no list', () => {
        show(pairs(['q1-1']));
        expect(
            within(sheet()).queryByRole('button', { name: 'Release some' }),
        ).toBeNull();
        press('Release');

        expect(within(sheet()).queryByRole('checkbox')).toBeNull();
        expect(sheet().textContent).toContain(
            'Not ready: Shoe cleaning (Cleaning)',
        );
    });

    it('f028 FR-018 what the queue does not follow is not in the list', () => {
        const of = pairs(['ready', 'ready']);
        show({
            ...of,
            items: [...of.items, bought('product', 'Laces', { line: 3 })],
        });
        press('Release some');

        expect(ticks()).toHaveLength(3);
        expect(sheet().textContent).not.toContain('Laces');
    });
});
