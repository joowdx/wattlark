import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import NewOrder from '@/components/NewOrder';
import Queue from '@/pages/Queue/Index';
import type {
    MarkedStep,
    OrderRow,
    QueueMachine,
    RunRow,
    StepSent,
} from '@/types';
import { bought, laundryOnly, PHOTO_LIMIT } from './queueRows';
import type { LaundryRow } from './queueRows';

// The owner's queue (014 US2, contracts/owner-web.md and app-ui.md "Queue").

type Visit = {
    onStart: () => void;
    onSuccess: () => void;
    onError: (errors: Record<string, string>) => void;
    onNetworkError: () => void;
    onFinish: () => void;
};
type Posted = {
    url: string;
    body: { submit_key: string; after: string | null; steps: StepSent[] };
    visit: Visit;
};
const page = vi.hoisted(() => ({
    url: '/shops/s1/queue',
    flash: {} as { step?: unknown },
    posted: [] as unknown[],
    replaced: [] as unknown[],
}));

vi.mock('@inertiajs/react', () => ({
    usePage: () => ({
        url: page.url,
        flash: page.flash,
        props: {
            currentShop: { id: 's1', time_zone: 'Asia/Manila' },
            labels: {
                statuses: {
                    running: 'Running',
                    finished: 'Finished',
                    idle: 'Idle',
                },
            },
        },
    }),
    router: {
        post: (url: string, body: object, visit: Visit) => {
            page.posted.push({ url, body, visit });
            visit.onStart();
        },
        reload: () => {},
        replace: (to: unknown) => page.replaced.push(to),
    },
    Link: ({ children, ...rest }: React.ComponentProps<'a'>) => (
        <a {...rest}>{children}</a>
    ),
    Form: ({ children }: { children: (s: object) => React.ReactNode }) => (
        <form>{children({ errors: {}, processing: false })}</form>
    ),
}));

const NOW = 1_768_435_200_000;
const MIN = 60_000;

const run = (
    kind: RunRow['kind'],
    no: number,
    more: Partial<RunRow> = {},
): RunRow => ({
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
});
const inside = (id: string, name: string, more: Partial<RunRow> = {}) => ({
    state: 'in' as const,
    machine: { id, name },
    put_in_ms: NOW - 40 * MIN,
    ...more,
});
const order = (number: number, more: Partial<LaundryRow> = {}): OrderRow =>
    laundryOnly({
        id: `o${number}`,
        number,
        name: null,
        stage: 'to_wash',
        since_ms: NOW - 25 * MIN,
        sold_ms: NOW - 60 * MIN,
        last_entry: null,
        undoes_next: null,
        items: [bought('washer', 'Wash'), bought('dryer', 'Dry')],
        runs: [run('washer', 1), run('dryer', 1)],
        void: null,
        owed: null,
        released: null,
        ...more,
    });
const machine = (
    id: string,
    name: string,
    kind: QueueMachine['kind'],
    code = 'idle',
    orders: string[] = [],
): QueueMachine => ({
    id,
    name,
    kind,
    status: { code, since_ms: NOW - 12 * MIN } as QueueMachine['status'],
    orders,
});
const MACHINES = [
    machine('w1', 'Washer 1', 'washer', 'running'),
    machine('w2', 'Washer 2', 'washer'),
    machine('d1', 'Dryer 1', 'dryer'),
    machine('d2', 'Dryer 2', 'dryer'),
];

const show = (orders: OrderRow[], machines = MACHINES) =>
    render(
        <Queue
            released_today={[]}
            has_services={false}
            to_check={[]}
            items={[]}
            families={[]}
            photo_limit={PHOTO_LIMIT}
            orders={orders}
            machines={machines}
            till={{ open_shift: null, methods: [] }}
            server_now_ms={NOW}
        />,
    );
const row = (number: number) =>
    document.querySelector<HTMLElement>(`[data-order="${number}"]`)!;
const sheet = () => screen.getByRole('dialog');
const press = (name: string | RegExp) =>
    fireEvent.click(within(sheet()).getByRole('button', { name }));
const buttons = () =>
    within(sheet())
        .getAllByRole('button')
        .map((b) => b.getAttribute('aria-label') ?? b.textContent);
const last = () => page.posted.at(-1) as Posted;

beforeEach(() => {
    vi.useFakeTimers({ now: NOW });
    page.url = '/shops/s1/queue';
    page.flash = {};
    page.posted.length = 0;
    page.replaced.length = 0;
});

afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('the queue', () => {
    it('f014 AS2-1 lists the stages with their numbers, the longest waiting first', () => {
        show([
            order(27, { since_ms: NOW - 5 * MIN }),
            order(24, { stage: 'ready' }),
            order(25, { since_ms: NOW - 25 * MIN }),
        ]);
        const headings = screen.getAllByRole('heading', { level: 2 });

        expect(headings.map((h) => h.textContent)).toEqual([
            'To wash 2',
            'Ready 1',
            'Released today 0',
        ]);
        expect(
            [...document.querySelectorAll('[data-order]')].map((r) =>
                r.getAttribute('data-order'),
            ),
        ).toEqual(['25', '27', '24']);
    });

    it('f014 FR-029 gives each stage its own drawing', () => {
        const stages = [
            'to_wash',
            'washing',
            'to_dry',
            'drying',
            'to_fold',
            'ready',
        ] as const;
        show(stages.map((stage, i) => order(i + 1, { stage })));
        const drawings = stages.map(
            (stage) =>
                document.querySelector(`[data-sign="${stage}"]`)!.innerHTML,
        );

        expect(new Set(drawings).size).toBe(stages.length);
    });

    it('f014 AS2-1 says that nothing waits', () => {
        show([]);

        expect(screen.getByText('Nothing in the queue.')).toBeTruthy();
    });

    it('f014 AS2-8 says how long an order waits and what its machine does', () => {
        show(
            [
                order(27),
                order(28, {
                    stage: 'washing',
                    runs: [run('washer', 1, inside('w1', 'Washer 1'))],
                }),
                order(29, {
                    name: 'Ana',
                    stage: 'washing',
                    runs: [
                        run(
                            'washer',
                            1,
                            inside('w2', 'Washer 2', {
                                finished_ms: NOW - 12 * MIN - 5_000,
                            }),
                        ),
                    ],
                }),
            ],
            MACHINES,
        );

        expect(row(27).textContent).toContain('Waiting 25 min');
        expect(row(28).textContent).toContain('Washer 1, running');
        expect(row(29).textContent).toContain('Washer 2, finished 12 min ago');
        expect(
            screen.getByRole('button', {
                name: 'Order 29, Ana, washing, Wash in Washer 2, finished 12 minutes ago',
            }),
        ).toBeTruthy();
    });

    it('f014 AS2-12 asks about clothes whose machine started again', () => {
        const again = inside('w2', 'Washer 2', { again: true });
        show([
            order(27, {
                stage: 'washing',
                runs: [run('washer', 1, again), run('dryer', 1)],
            }),
        ]);

        expect(row(27).textContent).toContain(
            'Taken out of Washer 2, or still in it?',
        );
        fireEvent.click(row(27));
        press('Still in it');
        expect(last().body.steps).toEqual([
            { step: 'still_in', run: { kind: 'washer', no: 1 } },
        ]);
    });

    it('f014 FR-006 marks a void', () => {
        show([order(27, { void: 'requested' }), order(28, { void: 'voided' })]);

        expect(row(27).textContent).toContain('Void requested');
        expect(row(28).textContent).toContain('Voided');
    });
});

describe('an order in the queue', () => {
    it('f014 AS2-3 goes in a machine with three taps, a free machine first', () => {
        show([order(27, { last_entry: 'e1' })]);
        fireEvent.click(row(27));
        press('Put in a washer, Wash');

        expect(
            [...document.querySelectorAll('[data-machine]')].map((m) =>
                m.getAttribute('data-machine'),
            ),
        ).toEqual(['Washer 2', 'Washer 1']);

        press(/Washer 2/);
        expect(last().url).toBe('/orders/o27/steps');
        expect(last().body.after).toBe('e1');
        expect(last().body.steps).toEqual([
            {
                step: 'put_in',
                run: { kind: 'washer', no: 1 },
                machine_id: 'w2',
                others: undefined,
            },
        ]);

        act(() => {
            last().visit.onFinish();
            last().visit.onSuccess();
        });
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('f014 AS2-7 says who is in the machine, and changes nothing until it is answered', () => {
        const dryers = [machine('d1', 'Dryer 1', 'dryer', 'finished', ['o28'])];
        show(
            [
                order(27, { stage: 'to_dry', runs: [run('dryer', 1)] }),
                order(28, {
                    name: 'Ben',
                    stage: 'drying',
                    runs: [run('dryer', 1, inside('d1', 'Dryer 1'))],
                }),
            ],
            dryers,
        );
        fireEvent.click(row(27));
        press('Put in a dryer, Dry');
        press(/Dryer 1/);

        expect(sheet().textContent).toContain('28 Ben is in Dryer 1.');
        expect(page.posted).toHaveLength(0);
        press('Back');
        press(/Dryer 1/);
        press("Ben's clothes were taken out");
        expect(last().body.steps[0]).toMatchObject({ others: 'taken_out' });
    });

    it('f014 AS2-7 names an order without a name by its number, and lets both be in it', () => {
        show(
            [
                order(27, { stage: 'to_dry', runs: [run('dryer', 1)] }),
                order(28, {
                    stage: 'drying',
                    runs: [run('dryer', 1, inside('d1', 'Dryer 1'))],
                }),
            ],
            [machine('d1', 'Dryer 1', 'dryer', 'finished', ['o28'])],
        );
        fireEvent.click(row(27));
        press('Put in a dryer, Dry');
        press(/Dryer 1/);

        expect(buttons()).toContain("Order 28's clothes were taken out");
        press('Both are in it');
        expect(last().body.steps[0]).toMatchObject({ others: 'together' });
    });

    it('f014 AS2-10 gives each load its own button', () => {
        const order27 = order(27, {
            stage: 'washing',
            runs: [
                run('washer', 1, inside('w1', 'Washer 1')),
                run('washer', 2),
                run('dryer', 1),
                run('dryer', 2),
            ],
        });
        show([order27]);

        expect(row(27).textContent).toContain('1 of 2 washes started');
        expect(row(27).textContent).toContain('Washer 1, running');
        fireEvent.click(row(27));
        expect(sheet().textContent).toContain('Load 1 · Wash, Dry');
        expect(sheet().textContent).toContain('Load 2 · Wash, DryWaiting');
        press('Put in a washer, Wash, load 2');
        press(/Washer 2/);
        expect(last().body.steps[0]).toMatchObject({
            run: { kind: 'washer', no: 2 },
        });
    });

    it('f014 AS2-10 says it for each of two washes in the same machine', () => {
        const complained = vi.spyOn(console, 'error');
        show([
            order(27, {
                stage: 'washing',
                runs: [
                    run('washer', 1, inside('w1', 'Washer 1')),
                    run('washer', 2, inside('w1', 'Washer 1')),
                ],
            }),
        ]);
        fireEvent.click(row(27));

        expect(
            within(sheet()).getAllByText('Wash in Washer 1, running'),
        ).toHaveLength(2);
        expect(complained).not.toHaveBeenCalled();
        complained.mockRestore();
    });

    it('f014 AS2-11 a wrong machine is put right', () => {
        show([
            order(27, {
                stage: 'washing',
                runs: [run('washer', 1, inside('w1', 'Washer 1'))],
            }),
        ]);
        fireEvent.click(row(27));
        press('Wrong washer, Wash');
        press(/Washer 2/);

        expect(last().body.steps[0]).toMatchObject({
            step: 'move',
            machine_id: 'w2',
        });
    });

    it('f014 AS2-9 is packed at once when everything was marked', () => {
        show([
            order(27, {
                stage: 'drying',
                runs: [
                    run('washer', 1, { state: 'out' }),
                    run('dryer', 1, inside('d1', 'Dryer 1')),
                ],
            }),
        ]);
        fireEvent.click(row(27));
        press('Packed');

        expect(last().body.steps).toEqual([{ step: 'packed' }]);
    });

    it('f014 FR-013 asks about each run nobody marked, and then packs', () => {
        show([
            order(27, {
                stage: 'washing',
                runs: [
                    run('dryer', 1),
                    run('washer', 1, inside('w1', 'Washer 1')),
                    run('washer', 2),
                ],
            }),
        ]);
        fireEvent.click(row(27));
        press('Packed');
        expect(sheet().textContent).toContain('Which washer was Wash 2 in?');
        press(/Washer 2/);

        expect(sheet().textContent).toContain('Which dryer was Dry in?');
        press('It was not dried');
        press('Save');
        expect(sheet().textContent).toContain('A reason is needed.');
        fireEvent.change(within(sheet()).getByRole('textbox'), {
            target: { value: ' Taken home wet ' },
        });
        expect(page.posted).toHaveLength(0);
        press('Save');

        expect(last().body.steps).toEqual([
            {
                step: 'put_in',
                run: { kind: 'washer', no: 2 },
                machine_id: 'w2',
                others: 'together',
            },
            {
                step: 'not_done',
                run: { kind: 'dryer', no: 1 },
                reason: 'Taken home wet',
            },
            { step: 'packed' },
        ]);
    });

    it('f014 AS2-11 the last step is taken back', () => {
        show([order(27, { last_entry: 'e2', undoes_next: 'e1' })]);
        fireEvent.click(row(27));
        press('Undo last step');

        expect(last().body).toMatchObject({
            after: 'e2',
            steps: [{ step: 'undo', undoes: 'e1' }],
        });
    });

    it('f014 AS5-2 shows the order as it is now when someone else just changed it', () => {
        const { rerender } = show([order(27)]);
        fireEvent.click(row(27));
        press('Put in a washer, Wash');
        press(/Washer 2/);
        const changed = order(27, {
            stage: 'washing',
            runs: [run('washer', 1, inside('w1', 'Washer 1'))],
        });
        act(() => {
            last().visit.onFinish();
            last().visit.onError({
                _code: 'order_changed',
                _form: 'This order was just changed.',
            });
        });
        rerender(
            <Queue
                released_today={[]}
                has_services={false}
                to_check={[]}
                items={[]}
                families={[]}
                photo_limit={PHOTO_LIMIT}
                orders={[changed]}
                machines={MACHINES}
                till={{ open_shift: null, methods: [] }}
                server_now_ms={NOW}
            />,
        );

        expect(sheet().textContent).toContain('This order was just changed.');
        expect(sheet().textContent).toContain('Washer 1, running');
        expect(buttons()).toContain('Taken out, Wash');
    });

    it('f014 FR-008 the same step sent again after a lost answer goes by the same key', () => {
        show([order(27, { stage: 'to_fold', runs: [] })]);
        fireEvent.click(row(27));
        press('Packed');
        const first = last().body.submit_key;
        act(() => {
            last().visit.onNetworkError();
            last().visit.onFinish();
        });
        expect(sheet().textContent).toContain(
            'Not saved. The server could not be reached.',
        );
        press('Packed');

        expect(page.posted).toHaveLength(2);
        expect(last().body.submit_key).toBe(first);
    });
});

describe('a machine that runs', () => {
    const BEN = order(28, {
        name: 'Ben',
        stage: 'washing',
        runs: [run('washer', 1, inside('w2', 'Washer 2'))],
    });
    const listed = () =>
        [...sheet().querySelectorAll('h4, [data-machine]')].map(
            (e) => e.getAttribute('data-machine') ?? e.textContent,
        );
    const questions = () => buttons().filter((b) => b !== 'Close');
    /** The list of washers for order 27, which is still to be washed. */
    const pickFrom = (machines: QueueMachine[], ...others: OrderRow[]) => {
        const shown = show([order(27), ...others], machines);
        fireEvent.click(row(27));
        press('Put in a washer, Wash');

        return shown;
    };
    const running = (id: string, name: string, orders: string[] = []) =>
        machine(id, name, 'washer', 'running', orders);

    it('f017 AS1-1 is listed last, under a heading of its own', () => {
        pickFrom(
            [
                running('w1', 'Washer 1'),
                machine('w2', 'Washer 2', 'washer', 'finished', ['o28']),
                machine('w3', 'Washer 3', 'washer', 'offline'),
                machine('w4', 'Washer 4', 'washer'),
                machine('w5', 'Washer 5', 'washer', 'finished'),
                machine('w6', 'Washer 6', 'washer'),
            ],
            BEN,
        );

        expect(listed()).toEqual([
            'Washer 4',
            'Washer 6',
            'Washer 3',
            'Washer 2',
            'Washer 5',
            'Running',
            'Washer 1',
        ]);
        expect(
            within(sheet()).getByRole('list', { name: 'Running' }).textContent,
        ).toContain('Washer 1');
        expect(sheet().textContent).not.toContain('is free');
    });

    it('f017 AS1-1 there is no heading when nothing runs', () => {
        pickFrom([machine('w1', 'Washer 1', 'washer')]);

        expect(listed()).toEqual(['Washer 1']);
    });

    it('f017 AS1-1 the list says that none is free, unless that is not known', () => {
        pickFrom([running('w1', 'Washer 1'), running('w2', 'Washer 2')]);
        expect(sheet().textContent).toContain('No washer is free.');
        expect(listed()[0]).toBe('Running');
        cleanup();

        pickFrom([
            running('w1', 'Washer 1'),
            machine('w2', 'Washer 2', 'washer', 'no_meter'),
        ]);
        expect(sheet().textContent).not.toContain('is free');
    });

    it('f017 AS1-10 is asked about before the order goes in it', () => {
        pickFrom([running('w1', 'Washer 1'), running('w2', 'Washer 2')]);
        press(/Washer 1/);

        expect(sheet().textContent).toContain('Washer 1 is running.');
        expect(questions()).toEqual([
            'They are already in it',
            'It has stopped',
            'Back',
        ]);
        expect(page.posted).toHaveLength(0);
        press('They are already in it');
        expect(last().body.steps).toEqual([
            {
                step: 'put_in',
                run: { kind: 'washer', no: 1 },
                machine_id: 'w1',
                running: 'in_it',
            },
        ]);
    });

    it('f017 AS1-10 can be said to have stopped', () => {
        pickFrom([running('w1', 'Washer 1')]);
        press(/Washer 1/);
        press('It has stopped');

        expect(last().body.steps[0]).toMatchObject({ running: 'stopped' });
    });

    it('f017 AS1-10 is asked about once, with the order that is in it', () => {
        pickFrom([running('w2', 'Washer 2', ['o28'])], BEN);
        press(/Washer 2/);
        expect(sheet().textContent).toContain(
            'Washer 2 is running with 28 Ben.',
        );
        expect(questions()).toEqual([
            'Both are in it',
            "It has stopped, Ben's were taken out",
            'Back',
        ]);

        press('Both are in it');
        expect(last().body.steps[0]).toMatchObject({
            others: 'together',
            running: 'in_it',
        });
        act(() => last().visit.onFinish());
        press("It has stopped, Ben's were taken out");
        expect(last().body.steps[0]).toMatchObject({
            others: 'taken_out',
            running: 'stopped',
        });
    });

    it('f017 AS1-10 names an order without a name by its number', () => {
        pickFrom([running('w2', 'Washer 2', ['o28'])], { ...BEN, name: null });
        press(/Washer 2/);

        expect(sheet().textContent).toContain(
            'Washer 2 is running with order 28.',
        );
        expect(questions()).toContain(
            "It has stopped, order 28's were taken out",
        );
    });

    it('f017 AS1-10 names each of several orders in it', () => {
        const cy = { ...BEN, id: 'o29', number: 29, name: null };
        pickFrom([running('w2', 'Washer 2', ['o28', 'o29'])], BEN, cy);
        press(/Washer 2/);

        expect(sheet().textContent).toContain(
            'Washer 2 is running with 28 Ben and order 29.',
        );
        expect(questions()).toEqual([
            'All are in it',
            'It has stopped, theirs were taken out',
            'Back',
        ]);
    });

    it('f017 AS1-8 nothing is recorded on the way back to the list', () => {
        pickFrom([
            running('w1', 'Washer 1'),
            machine('w2', 'Washer 2', 'washer'),
        ]);
        press(/Washer 1/);
        press('Back');

        expect(page.posted).toHaveLength(0);
        press(/Washer 2/);
        expect(last().body.steps[0]).toEqual({
            step: 'put_in',
            run: { kind: 'washer', no: 1 },
            machine_id: 'w2',
        });
    });

    it('f017 AS1-10 is asked about when a wrong machine is put right', () => {
        show([
            order(27, {
                stage: 'washing',
                runs: [run('washer', 1, inside('w2', 'Washer 2'))],
            }),
        ]);
        fireEvent.click(row(27));
        press('Wrong washer, Wash');
        press(/Washer 1/);
        press('They are already in it');

        expect(last().body.steps[0]).toMatchObject({
            step: 'move',
            machine_id: 'w1',
            running: 'in_it',
        });
    });

    const shown = (machines: QueueMachine[]) => (
        <Queue
            released_today={[]}
            has_services={false}
            to_check={[]}
            items={[]}
            families={[]}
            photo_limit={PHOTO_LIMIT}
            orders={[order(27)]}
            machines={machines}
            till={{ open_shift: null, methods: [] }}
            server_now_ms={NOW}
        />
    );

    it('f017 AS1-10 is still asked about when it stops while the question is open', () => {
        const { rerender } = pickFrom([running('w1', 'Washer 1')]);
        press(/Washer 1/);
        rerender(shown([machine('w1', 'Washer 1', 'washer')]));

        expect(questions()).toContain('It has stopped');
    });

    it('f017 AS1-10 that started while the list was open is asked about all the same', () => {
        const { rerender } = pickFrom([machine('w1', 'Washer 1', 'washer')]);
        press(/Washer 1/);
        act(() => {
            last().visit.onFinish();
            last().visit.onError({
                _code: 'machine_running',
                machine_id: 'Washer 1 is running.',
            });
        });
        rerender(shown([running('w1', 'Washer 1')]));

        expect(
            within(sheet()).getAllByText('Washer 1 is running.'),
        ).toHaveLength(1);
        press('Back');
        expect(listed()).toEqual(['Running', 'Washer 1']);
        press(/Washer 1/);
        press('It has stopped');
        expect(last().body.steps[0]).toMatchObject({ running: 'stopped' });
    });

    it("f017 FR-006 its run is not told as the order's until it could have stopped", () => {
        const stopped = (old_run_until_ms: number) =>
            order(27, {
                stage: 'washing',
                runs: [
                    run(
                        'washer',
                        1,
                        inside('w1', 'Washer 1', { old_run_until_ms }),
                    ),
                ],
            });
        show([stopped(NOW + MIN), { ...stopped(NOW), id: 'o30', number: 30 }]);

        expect(row(27).textContent).toContain('Washer 1');
        expect(row(27).textContent).not.toContain('running');
        expect(row(30).textContent).toContain('Washer 1, running');
    });
});

describe('after a step', () => {
    const step: MarkedStep = {
        order: 'o27',
        text: '27 is in Washer 2',
        undoes: 'e9',
        released: false,
    };

    it('f014 AS2-11 says what was marked, with Undo', () => {
        page.flash = { step };
        show([]);

        expect(screen.getByRole('status').textContent).toContain(
            '27 is in Washer 2',
        );
        fireEvent.click(screen.getByRole('button', { name: 'Undo' }));
        expect(last().body).toMatchObject({
            after: 'e9',
            steps: [{ step: 'undo', undoes: 'e9' }],
        });
    });

    it('f014 AS3-5 gives a release taken back at once its reason', () => {
        page.flash = {
            step: { ...step, text: '27 was released', released: true },
        };
        show([]);
        fireEvent.click(screen.getByRole('button', { name: 'Undo' }));

        expect(last().body.steps[0]).toMatchObject({
            reason: 'Tapped by mistake',
        });
    });

    it('f014 AS5-2 says why the step could not be taken back', () => {
        const queue = () => (
            <Queue
                released_today={[]}
                has_services={false}
                to_check={[]}
                items={[]}
                families={[]}
                photo_limit={PHOTO_LIMIT}
                orders={[]}
                machines={MACHINES}
                till={{ open_shift: null, methods: [] }}
                server_now_ms={NOW}
            />
        );
        page.flash = { step };
        const { rerender } = render(queue());
        fireEvent.click(screen.getByRole('button', { name: 'Undo' }));
        // The answer to a refused step says nothing about the one before.
        page.flash = {};
        rerender(queue());
        act(() => {
            last().visit.onError({
                _code: 'order_changed',
                _form: 'This order was just changed.',
            });
            last().visit.onFinish();
        });

        expect(screen.getByText('This order was just changed.')).toBeTruthy();
        expect(screen.queryByText('27 is in Washer 2')).toBeNull();

        page.flash = { step: { ...step, text: '28 is packed', undoes: 'e10' } };
        rerender(queue());
        expect(screen.queryByText('This order was just changed.')).toBeNull();
    });

    it('f014 AS2-11 offers no Undo of an undo', () => {
        page.flash = { step: { ...step, undoes: null } };
        show([]);

        expect(screen.queryByRole('button', { name: 'Undo' })).toBeNull();
    });
});

describe('a new order', () => {
    it('f014 AS2-3 opens in the queue from the sale that made it', () => {
        render(
            <NewOrder
                shopId="s1"
                order={{ id: 'o27', number: 27, name: null }}
                owed={null}
                onClose={() => {}}
            />,
        );
        const link = screen.getByRole('link', { name: 'Put in a machine' });
        expect(link.getAttribute('href')).toBe('/shops/s1/queue?order=o27');
        cleanup();

        page.url = '/shops/s1/queue?order=o27';
        show([order(27)]);
        expect(sheet().textContent).toContain('Order 27');

        fireEvent.click(screen.getAllByRole('button', { name: 'Close' })[0]);
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(page.replaced).toEqual([
            expect.objectContaining({ url: '/shops/s1/queue' }),
        ]);
    });
});
