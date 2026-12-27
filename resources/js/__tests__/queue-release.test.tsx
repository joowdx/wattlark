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
import type { OrderRow, RunRow, StepSent } from '@/types';
import { bought, laundryOnly, PHOTO_LIMIT } from './queueRows';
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

const queue = (orders: OrderRow[], back?: OrderRow[]) => (
    <Queue
        released_today={[]}
        has_services={false}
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
        press('Released');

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
        press('Release now');

        expect(sheet().textContent).toContain('Not done yet: Wash, 2 × Dry.');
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
        press('Release now');

        expect(sheet().textContent).toContain('Not packed yet.');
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
        expect(within(sheet()).queryByText('Released')).not.toBeNull();
        expect(
            within(sheet()).queryByRole('button', { name: 'Released' }),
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
        press('Release now');
        write('Taken home wet');
        fireEvent.click(screen.getAllByRole('button', { name: 'Close' })[0]);

        expect(screen.getByText('Throw away your changes?')).toBeTruthy();
    });

    it('f014 AS3-1 closes the order here', () => {
        const { rerender } = render(queue([order(27, { stage: 'ready' })]));
        fireEvent.click(row(27));
        press('Released');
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
