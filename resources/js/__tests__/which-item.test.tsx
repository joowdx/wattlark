import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Queue from '@/pages/Queue/Index';
import type { OrderRow, ServicePhoto, StepSent, ThingNow } from '@/types';
import { bought, pairsOf, partOf, PHOTO_LIMIT, SHOES } from './queueRows';

// The steps of an owner's queue, for one of an order or for all (028 US3, contracts/app-ui.md "Queue").

type Posted = {
    body: { after: string | null; steps: StepSent[] };
    visit: { onSuccess: () => void; onFinish: () => void };
};
const page = vi.hoisted(() => ({
    url: '/shops/s1/queue?in=q1',
    posted: [] as unknown[],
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
        post: (url: string, body: object, visit: object) =>
            page.posted.push({ url, body, visit }),
        reload: vi.fn(),
        replace: vi.fn(),
    },
    Link: ({ children, ...rest }: React.ComponentProps<'a'>) => (
        <a {...rest}>{children}</a>
    ),
    Form: () => null,
}));

/** Jan 15, 2:05 PM in Manila. */
const NOW = Date.UTC(2026, 0, 15, 6, 5);
const SINCE = NOW - 35 * 60_000;

const pairs = (steps: string[], more: Partial<OrderRow> = {}) =>
    pairsOf(17, steps, SINCE, more);
const queue = (order: OrderRow) => (
    <Queue
        orders={[order]}
        released_today={[]}
        queues={[SHOES]}
        to_check={[]}
        items={[]}
        families={[]}
        photo_limit={PHOTO_LIMIT}
        machines={[]}
        till={{ open_shift: null, methods: [] }}
        server_now_ms={NOW}
    />
);
const button = (name: string | RegExp) => screen.getByRole('button', { name });
const sheet = () => screen.getByRole('dialog');
const inSheet = (name: string | RegExp) =>
    within(sheet()).getByRole('button', { name });
const last = () => page.posted.at(-1) as Posted;
const shoe = (piece: number) => ({ line: 1, piece });

beforeEach(() => {
    vi.useFakeTimers({ now: NOW });
    page.posted = [];
});
afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('the button of a step', () => {
    it.each([
        ['q1-0', 'Start', { step: 'started', to_step_id: 'q1-1' }],
        ['q1-1', 'Drying', { step: 'started', to_step_id: 'q1-2' }],
        ['q1-2', 'Done', { step: 'finished' }],
    ])('f028 AS3-2 from %s says %s', (from, text, step) => {
        render(queue(pairs([from])));
        fireEvent.click(button(`${text}, order 17`));

        expect(last().body).toEqual(
            expect.objectContaining({
                after: 'e1',
                steps: [
                    {
                        ...step,
                        queue_id: 'q1',
                        from_step_id: from,
                        things: [shoe(1)],
                    },
                ],
            }),
        );
        expect(screen.queryByRole('dialog')).toBeNull();
    });
});

describe('several in one step', () => {
    it('f028 AS3-5 one of them goes on with a tap', () => {
        render(queue(pairs(['q1-0', 'q1-0', 'q1-1'])));
        fireEvent.click(button('Start, order 17'));

        expect(sheet().textContent).toContain('Which one goes to Cleaning?');
        expect(
            within(sheet())
                .getAllByRole('listitem')
                .map((li) => li.textContent),
        ).toEqual(['Shoe cleaning 1', 'Shoe cleaning 2']);
        fireEvent.click(inSheet('Shoe cleaning 2'));
        expect(last().body.steps).toMatchObject([{ things: [shoe(2)] }]);
    });

    it('f028 AS3-5 all of them go on with one', () => {
        render(queue(pairs(['q1-2', 'q1-2'])));
        fireEvent.click(button('Done, order 17'));
        expect(sheet().textContent).toContain('Which one is ready?');
        fireEvent.click(inSheet('All 2'));

        expect(last().body.steps).toMatchObject([
            { step: 'finished', things: [shoe(1), shoe(2)] },
        ]);
    });

    it('f028 AS3-5 All stays in view below many', () => {
        render(queue(pairs(Array<string>(30).fill('q1-0'))));
        fireEvent.click(button('Start, order 17'));

        expect(within(sheet()).getAllByRole('listitem')).toHaveLength(30);
        expect(inSheet('All 30').closest('ul, [data-scrolls]')).toBeNull();
    });

    it('f028 AS3-5 one that moved meanwhile leaves the list', () => {
        const { rerender } = render(queue(pairs(['q1-0', 'q1-0', 'q1-0'])));
        fireEvent.click(button('Start, order 17'));
        rerender(queue(pairs(['q1-0', 'q1-1', 'q1-0'])));
        expect(
            within(sheet())
                .getAllByRole('listitem')
                .map((li) => li.textContent),
        ).toEqual(['Shoe cleaning 1', 'Shoe cleaning 3']);

        rerender(queue(pairs(['q1-1', 'q1-1', 'q1-1'])));
        expect(within(sheet()).getByRole('alert').textContent).toBe(
            'Nothing of this order is here any more.',
        );
    });
});

describe('the opened order', () => {
    const withThings = (things: Partial<ThingNow>[]) =>
        pairs(['q1-0', 'q1-0'], {
            queues: [
                partOf(
                    SHOES,
                    things.map((more, i) => ({
                        thing: shoe(i + 1),
                        step: 'q1-0',
                        since_ms: SINCE,
                        by: null,
                        step_name: 'To do',
                        undoes_next: null,
                        released: null,
                        ...more,
                    })),
                ),
            ],
        });

    it('f028 AS3-3 AS3-9 has the step, who, when, the next step and Undo of each', () => {
        const washing = {
            step: 'q1-1',
            step_name: 'Washing',
            by: 'jun',
            undoes_next: 'e7',
        };
        render(queue(withThings([washing, {}])));
        fireEvent.click(document.querySelector('[data-order="17"]')!);
        const [first, second] = within(
            within(sheet()).getByRole('list', { name: 'In Shoes' }),
        ).getAllByRole('listitem');

        expect(first.textContent).toContain('Washing since 1:30 PM, by jun');
        expect(within(first).getByText('Drying')).toBeTruthy();
        expect(second.textContent).toContain('To do since 1:30 PM');
        expect(within(second).queryByText(/^Undo/)).toBeNull();

        fireEvent.click(inSheet('Undo Washing, Shoe cleaning 1'));
        expect(last().body.steps).toEqual([
            { step: 'undo', undoes: 'e7', things: [shoe(1)] },
        ]);
    });

    it('f028 AS3-6 only the photos of what has not started can change', () => {
        const photo = (id: string, piece: number): ServicePhoto => ({
            id,
            piece,
            sha256: id.repeat(64),
            taken_ms: SINCE,
            time_certain: true,
            state: 'here',
            erased_ms: null,
        });
        const item = bought('service', 'Shoe cleaning', {
            quantity: 2,
            queue_id: 'q1',
            asks_photo: 'optional',
            open_pieces: [2],
            photos: [photo('a', 1), photo('b', 2)],
        });
        render(queue({ ...withThings([{ step: 'q1-1' }, {}]), items: [item] }));
        fireEvent.click(document.querySelector('[data-order="17"]')!);

        expect(
            within(sheet())
                .getAllByRole('button', { name: /^Add photo/ })
                .map((b) => b.getAttribute('aria-label')),
        ).toEqual(['Add photo of Shoe cleaning 2']);
    });
});
