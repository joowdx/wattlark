import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ReactNode } from 'react';
import {
    afterEach,
    beforeAll,
    beforeEach,
    describe,
    expect,
    it,
    vi,
} from 'vitest';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import { startingAsks } from '@/lib/asks';
import Queue from '@/pages/Queue/Index';
import Unpaid from '@/pages/Queue/Unpaid';
import type {
    CounterMethod,
    OrderRow,
    PaymentInfo,
    RunRow,
    Sale,
    Stage,
    Till,
    UnpaidRow,
} from '@/types';
import { bought, laundryOnly, PHOTO_LIMIT } from './queueRows';
import type { LaundryRow } from './queueRows';

// Paying at pick-up (014 US8, contracts/owner-web.md): the sale, the queue, the list of what is
// owed, and taking the money.

type Sent = { url: string; body: Record<string, unknown> };
const page = vi.hoisted(() => ({
    sent: [] as Sent[],
    sold: null as ((page: unknown) => void) | null,
}));

vi.mock('@inertiajs/react', async () => {
    const React = await import('react');

    return {
        Link: ({ href, children }: { href: string; children: ReactNode }) => (
            <a href={href}>{children}</a>
        ),
        usePage: () => ({
            url: '/shops/s1/queue',
            flash: {},
            props: {
                role: 'owner',
                currentShop: {
                    id: 's1',
                    time_zone: 'Asia/Manila',
                    currency: 'PHP',
                },
                labels: { statuses: {} },
                unpaidOrders: 2,
            },
        }),
        router: {
            post: (url: string, body: Record<string, unknown>) =>
                page.sent.push({ url, body }),
            reload: vi.fn(),
        },
        Form: ({
            action,
            transform,
            children,
        }: {
            action: string;
            transform?: (data: object) => Record<string, unknown>;
            children: (state: object) => ReactNode;
        }) => (
            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    const typed = Object.fromEntries(
                        new FormData(e.currentTarget),
                    );
                    page.sent.push({
                        url: action,
                        body: transform?.(typed) ?? typed,
                    });
                }}
            >
                {children({ errors: {}, processing: false })}
            </form>
        ),
        useForm: <T extends Record<string, unknown>>(initial: T) => {
            const [data, setAll] = React.useState(initial);
            const change = React.useRef((d: T) => d as Record<string, unknown>);

            return {
                data,
                errors: {},
                processing: false,
                setData: (key: keyof T, value: unknown) =>
                    setAll((d) => ({ ...d, [key]: value })),
                transform: (fn: (d: T) => Record<string, unknown>) => {
                    change.current = fn;
                },
                post: (
                    url: string,
                    { onSuccess }: { onSuccess: (page: unknown) => void },
                ) => {
                    page.sent.push({ url, body: change.current(data) });
                    page.sold = onSuccess;
                },
                reset: () => setAll(initial),
            };
        },
    };
});

/** Jan 15, 2:05 PM in Manila. */
const NOW = Date.UTC(2026, 0, 15, 6, 5);
const HOUR = 3_600_000;
const money = (minor: number) => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});
const GCASH: CounterMethod = {
    id: 'm-gcash',
    version_id: 'v-gcash',
    name: 'GCash',
    asks_reference: true,
    number: null,
    code: null,
};
const TILL: Till = {
    open_shift: { id: 'sh1', attendant: 'ana', opened_ms: NOW, others: [] },
    methods: [GCASH],
};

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
const order = (stage: Stage, more: Partial<LaundryRow> = {}): OrderRow =>
    laundryOnly({
        id: 'o27',
        number: 27,
        name: 'Ana',
        stage,
        since_ms: NOW,
        sold_ms: NOW - 3 * HOUR,
        last_entry: 'e9',
        undoes_next: 'e9',
        items: [bought('washer', 'Wash'), bought('dryer', 'Dry')],
        runs: [run('washer', 'out'), run('dryer', 'out')],
        void: null,
        owed: money(14_000),
        released: null,
        ...more,
    });
const released: OrderRow['released'] = {
    ms: NOW - HOUR,
    by: 'jude',
    device: null,
    early: false,
    reason: 'Pays on Friday',
};

const sheet = () => screen.getByRole('dialog');
const press = (name: string | RegExp) =>
    fireEvent.click(within(sheet()).getByRole('button', { name }));
const submit = () => fireEvent.submit(sheet().querySelector('form')!);
const openOrder = (of: OrderRow) => {
    render(
        <Queue
            released_today={[]}
            has_services={false}
            orders={[of]}
            machines={[]}
            to_check={[]}
            photo_limit={PHOTO_LIMIT}
            till={TILL}
            server_now_ms={NOW}
        />,
    );
    fireEvent.click(document.querySelector('[data-order="27"]')!);
};

beforeAll(() => {
    Element.prototype.hasPointerCapture ??= () => false;
    Element.prototype.releasePointerCapture ??= () => {};
    Element.prototype.scrollIntoView ??= () => {};
});
beforeEach(() => {
    vi.useFakeTimers({ now: NOW });
    page.sent.length = 0;
});
afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('a sale to be paid later', () => {
    const item = (id: string, name: string, kind: 'washer' | 'service') => ({
        id,
        name,
        kind,
        price: money(7_000),
        ...startingAsks(kind),
        icon: null,
        colour: null,
        unit: null,
        on_hand: null,
        low: null,
    });
    const show = () =>
        render(
            <SaleForm
                shopId="s1"
                shiftId="sh1"
                items={[
                    item('wash', 'Wash', 'washer'),
                    item('soap', 'Detergent', 'service'),
                ]}
                currency="PHP"
                methods={[]}
                names={[]}
                photoLimit={{ bytes: 10, message: 'Too large.' }}
                submitKey="k1"
            />,
        );
    const add = (name: string) =>
        fireEvent.click(
            within(screen.getByRole('region', { name: 'Items' })).getByRole(
                'button',
                { name: new RegExp(`^${name}`) },
            ),
        );
    const later = () => screen.queryByRole('radio', { name: 'Pay later' });

    it('f014 AS8-2 is offered only with a wash, a dry or a tracked service', () => {
        show();
        add('Detergent');
        expect(later()).toBeNull();
        add('Wash');
        fireEvent.click(later()!);
        expect(
            screen.getByRole('button', { name: 'Record, not paid' }),
        ).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Remove Wash' }));

        // Without the wash it is an ordinary cash sale again.
        expect(later()).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));
        expect(page.sent.at(-1)!.body.payment).toBe('cash');
    });

    it('f014 AS8-1 is sent as one, and says that it is not paid', () => {
        show();
        add('Wash');
        add('Wash');
        fireEvent.click(later()!);
        fireEvent.click(
            screen.getByRole('button', { name: 'Record, not paid' }),
        );
        expect(page.sent.at(-1)!.body).toMatchObject({
            payment: 'later',
            version_id: null,
            reference: null,
        });

        act(() =>
            page.sold!({
                flash: { order: { id: 'o27', number: 27, name: null } },
                props: {},
            }),
        );
        expect(within(sheet()).getByText('Not paid ₱140.00')).toBeTruthy();
    });
});

describe('an order that is not paid', () => {
    it('f014 FR-031 says so with the amount at every stage', () => {
        const stages: Stage[] = [
            'to_wash',
            'washing',
            'to_dry',
            'drying',
            'to_fold',
            'ready',
        ];
        render(
            <Queue
                released_today={[]}
                has_services={false}
                to_check={[]}
                photo_limit={PHOTO_LIMIT}
                orders={stages.map((stage, i) =>
                    order(stage, { id: stage, number: i + 1 }),
                )}
                machines={[]}
                till={TILL}
                server_now_ms={NOW}
            />,
        );
        expect(screen.getAllByText('Not paid ₱140.00')).toHaveLength(6);
        expect(
            document.querySelector('[data-order="1"]')!.textContent,
        ).toContain('not paid 140 pesos');
    });

    it('f014 AS8-5 is paid first when it is ready, and released in one go', () => {
        openOrder(order('ready'));
        expect(
            within(sheet()).queryByRole('button', { name: 'Released' }),
        ).toBeNull();
        press('Take payment');
        expect(sheet().textContent).toContain("Goes into ana's open shift.");
        press('Take ₱140.00 and release');
        submit();

        expect(page.sent.at(-1)).toMatchObject({
            url: '/orders/o27/payments',
            body: {
                shift_id: 'sh1',
                amount_minor: 14_000,
                payment: 'cash',
                version_id: null,
                reference: null,
                release: true,
            },
        });
        expect(
            String(page.sent.at(-1)!.body.submit_key).length,
        ).toBeGreaterThan(15);
    });

    it('f014 AS8-3 AS8-8 can be paid while it is washed, with the number of the receipt', () => {
        openOrder(order('to_dry'));
        press('Take payment');
        fireEvent.click(within(sheet()).getByRole('radio', { name: 'GCash' }));
        fireEvent.change(within(sheet()).getByRole('textbox'), {
            target: { value: '1234567890123' },
        });
        submit();

        expect(page.sent.at(-1)!.body).toMatchObject({
            payment: 'method',
            version_id: 'v-gcash',
            reference: '1234567890123',
            release: false,
        });
    });

    it('f014 AS8-3 goes by the same key until something else is sent', () => {
        openOrder(order('to_dry'));
        press('Take payment');
        const key = () => {
            submit();

            return page.sent.at(-1)!.body.submit_key;
        };
        const cash = key();
        expect(key()).toBe(cash);
        fireEvent.click(within(sheet()).getByRole('radio', { name: 'GCash' }));
        const gcash = key();
        expect(gcash).not.toBe(cash);
        fireEvent.change(within(sheet()).getByRole('textbox'), {
            target: { value: '1234567890123' },
        });
        expect(key()).not.toBe(gcash);
    });

    it('f014 AS8-8 a payment that is not sent yet is not thrown away unasked', () => {
        openOrder(order('to_dry'));
        press('Take payment');
        fireEvent.click(within(sheet()).getByRole('radio', { name: 'GCash' }));
        press('Close');

        expect(screen.getByText('Throw away your changes?')).toBeTruthy();
    });

    it('f014 AS1-3 a name goes by a new key when it changes, and is not thrown away unasked', () => {
        openOrder(order('to_dry'));
        press('Change the name');
        submit();
        const first = page.sent.at(-1)!.body;
        fireEvent.change(within(sheet()).getByRole('textbox'), {
            target: { value: 'Ana Reyes' },
        });
        submit();
        const second = page.sent.at(-1)!.body;

        expect(second.name).toBe('Ana Reyes');
        expect(second.submit_key).not.toBe(first.submit_key);
        press('Close');
        expect(screen.getByText('Throw away your changes?')).toBeTruthy();
    });

    it('f014 AS8-6 is released without payment only with a reason', () => {
        openOrder(order('ready'));
        press('Release without payment');
        expect(sheet().textContent).toContain('Not paid ₱140.00.');
        fireEvent.change(within(sheet()).getByRole('textbox'), {
            target: { value: 'Pays on Friday' },
        });
        submit();

        expect(page.sent.at(-1)).toMatchObject({
            url: '/orders/o27/steps',
            body: { steps: [{ step: 'released', reason: 'Pays on Friday' }] },
        });
    });
});

describe('Queue/Unpaid', () => {
    const row = (number: number, more: Partial<UnpaidRow>): UnpaidRow => ({
        ...order('washing', { id: `o${number}`, number }),
        sold_by: 'jun',
        ...more,
    });
    const show = (orders: UnpaidRow[]) =>
        render(
            <Unpaid
                orders={orders}
                total={money(23_000)}
                till={TILL}
                server_now_ms={NOW}
            />,
        );

    it('f014 AS8-9 lists what is owed, with the total and the number of orders', () => {
        show([
            row(27, { stage: 'released', released }),
            row(28, { owed: money(9_000), name: null }),
        ]);

        expect(screen.getByText('₱230.00')).toBeTruthy();
        const [first, second] = screen.getAllByRole('row').slice(1);
        expect(first.textContent).toContain('₱140.00');
        expect(first.textContent).toContain('3 h');
        expect(first.textContent).toContain('jun');
        expect(first.textContent).toContain('Released without payment');
        expect(second.textContent).toContain('₱90.00');
        expect(second.textContent).toContain('Washing');
    });

    it('f014 AS8-3 takes the payment of an order from its row', () => {
        show([row(27, {})]);
        fireEvent.click(
            screen.getByRole('button', { name: 'Take payment, order 27' }),
        );
        submit();

        expect(page.sent.at(-1)).toMatchObject({
            url: '/orders/o27/payments',
            body: { amount_minor: 14_000, payment: 'cash', release: false },
        });
    });

    it('says when nothing is owed', () => {
        show([]);
        expect(screen.getByText('Every order is paid.')).toBeTruthy();
    });
});

describe('a sale that was to be paid later', () => {
    const payment: PaymentInfo = {
        id: 'p1',
        ts_ms: NOW - HOUR,
        arrived_ms: NOW - HOUR,
        time_certain: true,
        by: 'ana',
        by_owner: false,
        device: 'Tablet 1',
        amount: money(14_000),
        payment: 'cash',
        method: null,
        reference: null,
        ref_source: null,
        ref_read: null,
        photo: 'none',
        receipt_amount: null,
        old_details: false,
        deleted_method: false,
        state: 'counts',
        undos: [],
        can_undo: true,
    };
    const sale = (more: Partial<Sale>) =>
        ({
            id: 'sale1',
            order: null,
            ts_ms: NOW - 3 * HOUR,
            arrived_ms: NOW - 3 * HOUR,
            time_certain: true,
            recorded_by: 'jun',
            by_owner: false,
            place: null,
            device: null,
            payment: 'later',
            method: null,
            photo: 'none',
            total: money(14_000),
            lines: [],
            state: 'recorded',
            voids: [],
            can_request_void: false,
            owed: true,
            payments: [],
            photo_changes: [],
            ...more,
        }) as unknown as Sale;
    const show = (more: Partial<Sale>) =>
        render(<SaleList sales={[sale(more)]} tz="Asia/Manila" />);

    it('f014 AS8-7 says that it is not paid, or when, by whom and how it was', () => {
        show({});
        expect(screen.getByText('Not paid')).toBeTruthy();
        cleanup();

        show({ owed: false, payments: [payment] });
        expect(screen.getByText('Paid later')).toBeTruthy();
        const paid = screen.getByRole('list', { name: 'Payments' });
        expect(paid.textContent).toMatch(/Paid ₱140\.00, Cash, .*1:05/);
        expect(paid.textContent).toContain('ana');
    });

    it('f014 AS8-11 takes a payment back with a reason, and keeps it in sight', () => {
        show({ owed: false, payments: [payment] });
        fireEvent.click(screen.getByRole('button', { name: 'Undo payment' }));
        fireEvent.change(within(sheet()).getByLabelText('Reason'), {
            target: { value: 'Wrong order' },
        });
        submit();
        expect(page.sent.at(-1)).toEqual({
            url: '/payments/p1/undo',
            body: { reason: 'Wrong order' },
        });
        cleanup();

        show({
            payments: [
                {
                    ...payment,
                    state: 'undone',
                    can_undo: false,
                    undos: [
                        {
                            id: 'u1',
                            reason: 'Wrong order',
                            requested_by: 'ana',
                            device: null,
                            requested_ms: NOW,
                            arrived_ms: NOW,
                            time_certain: true,
                            decision: {
                                outcome: 'approve',
                                note: null,
                                by: 'jude',
                                ts_ms: NOW,
                            },
                            after_close: false,
                        },
                    ],
                },
            ],
        });
        const list = screen.getByRole('list', { name: 'Payments' });
        expect(list.textContent).toContain('Undone');
        expect(list.textContent).toContain(
            'ana asked to undo the payment: “Wrong order”',
        );
        expect(
            screen.queryByRole('button', { name: 'Undo payment' }),
        ).toBeNull();
    });
});
