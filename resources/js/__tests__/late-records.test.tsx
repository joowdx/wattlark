import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import LateTimes from '@/components/LateTimes';
import OfflineNotice from '@/components/OfflineNotice';
import SalesTabs from '@/components/SalesTabs';
import ShiftSummaryCard from '@/components/ShiftSummary';
import HeldRecords from '@/pages/HeldRecords';
import ShiftShow from '@/pages/Shifts/Show';
import type {
    HeldRecordRow,
    MethodTotal,
    Money,
    Sale,
    ShiftSummary,
} from '@/types';

// Records that arrived late or wait for the owner, in the words of 013 contracts/owner-web.md.

const state = vi.hoisted(() => ({
    posted: [] as { url: string; body: Record<string, unknown> }[],
    errors: {} as Record<string, string>,
    props: {} as Record<string, unknown>,
}));

vi.mock('@/layouts/AppLayout', () => ({
    default: ({ children }: { children: ReactNode }) => <main>{children}</main>,
}));

vi.mock('@inertiajs/react', async () => {
    const React = await import('react');

    return {
        Link: (props: ComponentProps<'a'>) => <a {...props} />,
        usePage: () => ({
            props: {
                role: 'owner',
                currentShop: { id: 'shop-1', time_zone: 'Asia/Manila' },
                heldRecords: { waiting: 0, ever: false },
                offlineDevices: [],
                ...state.props,
            },
            flash: {},
        }),
        useForm: <T extends Record<string, unknown>>(initial: T) => {
            const [data, setAll] = React.useState(initial);
            const transform = React.useRef(
                (d: T) => d as Record<string, unknown>,
            );

            return {
                data,
                errors: state.errors,
                processing: false,
                setData: (key: keyof T, value: unknown) =>
                    setAll((d) => ({ ...d, [key]: value })),
                transform: (fn: (d: T) => Record<string, unknown>) => {
                    transform.current = fn;
                },
                post: (url: string) =>
                    state.posted.push({ url, body: transform.current(data) }),
                reset: () => setAll(initial),
            };
        },
    };
});

const at = (time: string) => Date.parse(`2026-12-24T${time}:00+08:00`);

beforeEach(() => vi.setSystemTime(at('18:00')));

afterEach(() => {
    cleanup();
    vi.useRealTimers();
    state.posted = [];
    state.errors = {};
    state.props = {};
});

const peso = (minor: number): Money => ({
    minor,
    text: `${minor < 0 ? '−' : ''}₱${(Math.abs(minor) / 100).toFixed(2)}`,
});

/** The page's text with plain spaces. */
const text = (el: Element = document.body) =>
    (el.textContent ?? '').replaceAll(/\s+/g, ' ');

/** Of a line that asked for no photo. */
const NOTHING = { photos: 0, no_photo: null, photo_missing: false };

const held = (more: Partial<HeldRecordRow> = {}): HeldRecordRow => ({
    id: 'rec-1',
    kind: 'sale',
    reason: 'made_after_disable',
    attendant: 'ana',
    device: 'Counter tablet',
    made_ms: at('14:05'),
    time_certain: true,
    arrived_ms: at('16:40'),
    content: {
        type: 'sale',
        payment: 'method',
        sale_id: null,
        order_number: null,
        name: null,
        method: { id: 'm-gcash', name: 'GCash' },
        reference: 'GC-1',
        ref_source: 'typed',
        ref_read: null,
        photo: 'none',
        receipt_amount: null,
        old_details: false,
        deleted_method: false,
        total: peso(9_000),
        name_missing: false,
        lines: [
            {
                name: 'Wash',
                quantity: 1,
                unit_price: peso(6_000),
                parts: [],
                ...NOTHING,
            },
            {
                name: 'Soap',
                quantity: 2,
                unit_price: peso(1_500),
                parts: [],
                ...NOTHING,
            },
        ],
    },
    raw: null,
    clash: null,
    wrong_price: null,
    wrong_parts: null,
    belongs_to: null,
    waiting: 0,
    decision: null,
    ...more,
});

describe('held records', () => {
    it('f013 AS6-4 a card says what it is, who made it, when and why it waits', () => {
        render(<HeldRecords open={[held()]} decided={[]} />);

        const page = text();
        expect(page).toContain('Sale of ₱90.00');
        expect(page).toContain('ana · Counter tablet');
        expect(page).toContain('Made 2:05 PM · arrived 4:40 PM');
        expect(page).toContain('1 × Wash, ₱60.00 each');
        expect(page).toContain('2 × Soap, ₱15.00 each');
        expect(page).toContain('GCash, reference GC-1');
        expect(page).toContain('Made after ana was disabled');
        expect(page).toContain('Not in any total until you decide.');
        expect(page).not.toContain('Time not certain');
    });

    it('f013 AS6-4 every reason has its words', () => {
        const words = (more: Partial<HeldRecordRow>) => {
            render(<HeldRecords open={[held(more)]} decided={[]} />);
            const said = text(screen.getByTestId('held-reason'));
            cleanup();

            return said;
        };

        expect(words({ reason: 'made_after_revoke' })).toBe(
            'Made after this device was revoked',
        );
        expect(words({ reason: 'unknown_sign_in' })).toBe(
            'ana never signed in on this device',
        );
        expect(words({ reason: 'unknown_sign_in', attendant: null })).toBe(
            'Someone never signed in on this device',
        );
        expect(
            words({
                reason: 'unknown_price',
                wrong_price: { item: 'Wash', price: peso(6_500) },
            }),
        ).toBe('Wash never had the price ₱65.00');
        expect(words({ reason: 'shift_already_closed' })).toBe(
            'This shift is already closed',
        );
        expect(words({ reason: 'void_live' })).toBe(
            'This sale already has a void request',
        );
        expect(words({ reason: 'unreadable' })).toBe(
            'The server could not read or store it',
        );
        expect(words({ reason: 'cannot_store' })).toBe(
            'The server could not read or store it',
        );
    });

    it('f013 AS6-4 a reused reference links to the sale that has it', () => {
        const clash = { ts_ms: at('13:00'), total: peso(6_000) };
        const { rerender } = render(
            <HeldRecords
                open={[
                    held({
                        reason: 'reference_used',
                        clash: {
                            ...clash,
                            shift_id: 'shift-9',
                            date: '2026-12-24',
                        },
                    }),
                ]}
                decided={[]}
            />,
        );
        const link = () => screen.getByRole('link', { name: 'another sale' });
        expect(text(screen.getByTestId('held-reason'))).toBe(
            'This reference is already on another sale',
        );
        expect(link().getAttribute('href')).toBe('/shifts/shift-9');

        rerender(
            <HeldRecords
                open={[
                    held({
                        reason: 'reference_used',
                        clash: { ...clash, shift_id: null, date: '2026-12-24' },
                    }),
                ]}
                decided={[]}
            />,
        );
        expect(link().getAttribute('href')).toBe(
            '/shops/shop-1/counter/2026-12-24',
        );
    });

    it('f013 AS6-4 a record of a held shift links to that shift’s card', () => {
        render(
            <HeldRecords
                open={[
                    held({
                        id: 'rec-1',
                        kind: 'shift_open',
                        content: {
                            type: 'shift_open',
                            opening_float: peso(50_000),
                        },
                        waiting: 1,
                    }),
                    held({
                        id: 'rec-2',
                        reason: 'waits_for_held',
                        belongs_to: { id: 'rec-1', kind: 'shift_open' },
                    }),
                ]}
                decided={[]}
            />,
        );
        const link = screen.getByRole('link', { name: 'shift' });
        expect(text(link.parentElement!)).toBe('Belongs to a held shift');
        expect(link.getAttribute('href')).toBe('#held-rec-1');
        expect(document.getElementById('held-rec-1')).toBeTruthy();
        expect(text()).toContain('Float ₱500.00');
    });

    const ORDER = { id: 'o27', number: 27, name: 'Mrs. Reyes' };

    it('f014 AS6-1 held steps say what was marked on which order', () => {
        render(
            <HeldRecords
                open={[
                    held({
                        kind: 'queue',
                        reason: 'cannot_store',
                        content: {
                            type: 'queue',
                            order: ORDER,
                            name: null,
                            steps: [
                                {
                                    step: 'put_in',
                                    run: { kind: 'washer', no: 2 },
                                    machine: 'Washer 1',
                                    reason: null,
                                },
                                {
                                    step: 'not_done',
                                    run: { kind: 'dryer', no: 1 },
                                    machine: null,
                                    reason: 'It rained in',
                                },
                            ],
                        },
                    }),
                ]}
                decided={[]}
            />,
        );
        expect(text()).toContain('Queue step');
        const steps = screen.getAllByRole('listitem').map((li) => text(li));
        expect(steps).toContain('Wash 2 put in Washer 1');
        expect(steps).toContain('Dry not done: “It rained in”');
        const link = screen.getByRole('link', { name: 'Order 27 Mrs. Reyes' });
        expect(link.getAttribute('href')).toBe('/orders/o27');
    });

    it('f014 FR-016 a held release says that the order is not paid', () => {
        render(
            <HeldRecords
                open={[
                    held({
                        kind: 'queue',
                        reason: 'not_paid',
                        content: {
                            type: 'queue',
                            order: ORDER,
                            name: null,
                            steps: [
                                {
                                    step: 'released',
                                    run: null,
                                    machine: null,
                                    reason: null,
                                },
                            ],
                        },
                    }),
                ]}
                decided={[]}
            />,
        );
        expect(text(screen.getByTestId('held-reason'))).toBe('27 is not paid.');
    });

    it('f014 AS8-13 a held payment says how much, how and for which order', () => {
        render(
            <HeldRecords
                open={[
                    held({
                        kind: 'payment',
                        reason: 'reference_used',
                        content: {
                            type: 'payment',
                            payment: 'method',
                            payment_id: null,
                            order: ORDER,
                            amount: peso(14_000),
                            method: { id: 'm-gcash', name: 'GCash' },
                            reference: 'GC-1',
                            ref_source: 'typed',
                            ref_read: null,
                            photo: 'none',
                            receipt_amount: null,
                            old_details: false,
                            deleted_method: false,
                        },
                    }),
                    held({
                        id: 'rec-2',
                        kind: 'payment_undo',
                        reason: 'waits_for_held',
                        belongs_to: { id: 'rec-1', kind: 'payment' },
                        content: {
                            type: 'payment_undo',
                            reason: 'Wrong order',
                            order: null,
                            amount: null,
                        },
                    }),
                ]}
                decided={[]}
            />,
        );
        const page = text();
        expect(page).toContain('Payment of ₱140.00');
        expect(page).toContain('GCash, reference GC-1');
        expect(page).toContain('Belongs to a held payment');
        expect(page).toContain('A held payment: “Wrong order”');
    });

    it('f014 AS8-1 a held sale to be paid later says so', () => {
        const sale = held().content as Extract<
            HeldRecordRow['content'],
            { type: 'sale' }
        >;
        const content = {
            ...sale,
            payment: 'later' as const,
            method: null,
            reference: null,
            ref_source: null,
            order_number: 27,
        };
        render(<HeldRecords open={[held({ content })]} decided={[]} />);
        expect(text()).toContain('Order 27');
        expect(text()).toContain('Pay later');
    });

    it('f013 AS6-4 the owner decides with a reason, and may decide what belongs to it too', () => {
        render(<HeldRecords open={[held({ waiting: 2 })]} decided={[]} />);
        fireEvent.change(screen.getByLabelText('Reason'), {
            target: { value: 'She worked that day' },
        });
        fireEvent.click(screen.getByRole('button', { name: 'Refuse' }));
        fireEvent.click(
            screen.getByLabelText('Same answer for the 2 records of this sale'),
        );
        fireEvent.click(screen.getByRole('button', { name: 'Accept' }));

        const body = { reason: 'She worked that day', anyway: false };
        expect(state.posted).toEqual([
            {
                url: '/held/rec-1/decision',
                body: { ...body, outcome: 'refuse', with_waiting: false },
            },
            {
                url: '/held/rec-1/decision',
                body: { ...body, outcome: 'accept', with_waiting: true },
            },
        ]);
        expect(screen.queryByText('Accept anyway')).toBeNull();
    });

    it('f016 AS4-7 the tick box is the one of the set, and its words tick it too', () => {
        render(<HeldRecords open={[held({ waiting: 1 })]} decided={[]} />);
        const box = screen.getByRole('checkbox', {
            name: 'Same answer for the 1 record of this sale',
        });
        expect(box.dataset.slot).toBe('checkbox');
        expect(box.getAttribute('aria-checked')).toBe('false');
        fireEvent.click(screen.getByText(/^Same answer for the/));
        expect(box.getAttribute('aria-checked')).toBe('true');
        fireEvent.click(box);
        expect(box.getAttribute('aria-checked')).toBe('false');
    });

    it('f013 AS6-4 another problem is told, and may be accepted anyway', () => {
        state.errors = {
            _code: 'reference_used',
            outcome: 'That reference is on another sale.',
        };
        render(<HeldRecords open={[held()]} decided={[]} />);
        expect(
            screen.getByText('That reference is on another sale.'),
        ).toBeTruthy();
        fireEvent.click(screen.getByRole('button', { name: 'Accept anyway' }));
        expect(state.posted[0].body).toMatchObject({
            outcome: 'accept',
            anyway: true,
        });
    });

    it.each(['photo_needed', 'name_needed'])(
        'f021 AS3-1 a sale may be accepted anyway without what it asks for (%s)',
        (_code) => {
            state.errors = { _code, outcome: 'Shoe cleaning needs a photo.' };
            render(<HeldRecords open={[held()]} decided={[]} />);
            fireEvent.click(
                screen.getByRole('button', { name: 'Accept anyway' }),
            );
            expect(state.posted[0].body).toMatchObject({
                outcome: 'accept',
                anyway: true,
            });
        },
    );

    it('f018 AS6-3 a sale of a package with other parts says so, and can be accepted', () => {
        render(
            <HeldRecords
                open={[
                    held({
                        reason: 'unknown_parts',
                        wrong_parts: {
                            item: 'Full',
                            why: 'parts',
                            taken_with: null,
                        },
                    }),
                ]}
                decided={[]}
            />,
        );
        expect(text(screen.getByTestId('held-reason'))).toBe(
            'Full never had these parts before this sale.',
        );
        fireEvent.click(screen.getByRole('button', { name: 'Accept' }));
        expect(state.posted[0].body).toMatchObject({ outcome: 'accept' });
    });

    it.each([
        [
            { item: 'Rush Service', why: 'alone', taken_with: null },
            'Rush Service was never sold on its own before this sale.',
        ],
        [
            { item: 'Laces', why: 'offer', taken_with: 'Deep Cleaning' },
            'Laces was never offered so with Deep Cleaning before this sale.',
        ],
        [
            { item: 'Glue', why: 'variants', taken_with: null },
            'Glue now comes in variants.',
        ],
        [null, 'A package never had these parts before this sale.'],
    ] as const)(
        'f024 AS6-3 says what of a sale never was so: %o',
        (wrong_parts, said) => {
            render(
                <HeldRecords
                    open={[held({ reason: 'unknown_parts', wrong_parts })]}
                    decided={[]}
                />,
            );
            expect(text(screen.getByTestId('held-reason'))).toBe(said);
        },
    );

    it('f018 AS6-3 parts it never had, found after another problem, may be accepted anyway', () => {
        state.errors = {
            _code: 'unknown_parts',
            outcome: 'Full never had these parts before this sale.',
        };
        render(<HeldRecords open={[held()]} decided={[]} />);
        fireEvent.click(screen.getByRole('button', { name: 'Accept anyway' }));
        expect(state.posted[0].body).toMatchObject({
            outcome: 'accept',
            anyway: true,
        });
    });

    it('f013 AS6-4 one the server cannot read shows what arrived', () => {
        render(
            <HeldRecords
                open={[
                    held({
                        kind: null,
                        reason: 'unreadable',
                        content: null,
                        raw: '{"kind":"tip"}',
                    }),
                ]}
                decided={[]}
            />,
        );
        expect(text()).toContain('Unreadable record');
        expect(screen.getByText('{"kind":"tip"}')).toBeTruthy();
    });

    it('f013 AS6-4 a decided one says who, when and why', () => {
        const decision = {
            outcome: 'refuse' as const,
            reason: 'Rung up twice',
            by: 'jude',
            ts_ms: at('17:10'),
        };
        render(<HeldRecords open={[]} decided={[held({ decision })]} />);
        expect(text()).toContain('No records are waiting for you.');
        expect(text()).toContain('Refused by jude, 5:10 PM: “Rung up twice”');
        expect(screen.queryByRole('button', { name: 'Accept' })).toBeNull();
    });

    it('f013 AS6-4 the menu counts them, and leaves the page out until there was one', () => {
        const { rerender } = render(<SalesTabs current="shifts" />);
        expect(screen.queryByText(/^Held/)).toBeNull();

        state.props = { heldRecords: { waiting: 2, ever: true } };
        rerender(<SalesTabs current="shifts" />);
        const link = screen.getByRole('link', {
            name: 'Held, 2 waiting',
        });
        expect(link.getAttribute('href')).toBe('/shops/shop-1/held');

        state.props = { heldRecords: { waiting: 0, ever: true } };
        rerender(<SalesTabs current="shifts" />);
        expect(screen.getByRole('link', { name: 'Held' })).toBeTruthy();
    });
});

describe('both times', () => {
    it('f013 AS6-1 a late record shows when it was made and when it arrived', () => {
        const { rerender } = render(
            <LateTimes
                ms={at('14:05')}
                arrivedMs={at('16:40')}
                certain={true}
            />,
        );
        expect(text()).toBe('Made 2:05 PM · arrived 4:40 PM');

        rerender(
            <LateTimes
                ms={at('14:05')}
                arrivedMs={at('14:06')}
                certain={true}
            />,
        );
        expect(text()).toBe('');

        rerender(
            <LateTimes
                ms={at('14:05')}
                arrivedMs={at('14:05')}
                certain={false}
            />,
        );
        expect(text()).toBe('Time not certain');

        rerender(
            <LateTimes
                verb="Closed"
                ms={at('14:05')}
                arrivedMs={at('16:40')}
                certain={false}
            />,
        );
        expect(text()).toBe(
            'Closed 2:05 PM · arrived 4:40 PM · Time not certain',
        );
    });
});

describe('the offline line', () => {
    const away = { name: 'Counter tablet', last_seen_ms: at('14:05') };

    it('f013 AS6-1 says that a period which can still change may miss sales', () => {
        state.props = { offlineDevices: [{ ...away, waiting: 0 }] };
        const { rerender } = render(<OfflineNotice endMs={null} />);
        const line =
            'Counter tablet is offline since 2:05 PM. Sales may be missing.';
        expect(text()).toBe(line);

        rerender(<OfflineNotice endMs={at('15:00')} />);
        expect(text()).toBe(line);

        rerender(<OfflineNotice endMs={at('14:00')} />);
        expect(text()).toBe('');
    });
});

const gcash = (minor: number): MethodTotal => ({
    id: 'm-gcash',
    name: 'GCash',
    total: peso(minor),
});

const closed: ShiftSummary = {
    id: 'shift-1',
    attendant: 'ana',
    opened_ms: at('08:00'),
    opened_arrived_ms: at('08:00'),
    opened_certain: true,
    closed_ms: at('15:00'),
    closed_arrived_ms: at('16:40'),
    closed_certain: true,
    closed_by: 'ana',
    opened_device: 'Counter tablet',
    closed_device: 'Counter tablet',
    age_ms: null,
    float: peso(50_000),
    cash: peso(142_000),
    cash_at_closing: peso(70_000),
    owner_cash: null,
    methods: [gcash(30_000)],
    methods_at_closing: [gcash(30_000)],
    voided: peso(9_000),
    pending_count: 0,
    expected: peso(120_000),
    counted: peso(190_000),
    difference: peso(70_000),
    adjustment: {
        late_count: 9,
        late: peso(81_000),
        voided_count: 1,
        voided: peso(9_000),
        undone_count: 0,
        undone: peso(0),
        moved: null,
        expected_now: peso(192_000),
        difference_now: peso(-2_000),
    },
    after_closing: { count: 1, cash: peso(6_000), methods: [] },
    overlaps: [
        {
            id: 'shift-2',
            attendant: 'jun',
            from_ms: at('13:00'),
            to_ms: at('15:00'),
        },
    ],
    offline: [
        {
            device: 'Counter tablet',
            from_ms: at('14:05'),
            to_ms: at('16:40'),
            late_sales: 9,
        },
    ],
    clock_flag: false,
};

const sale: Sale = {
    order: null,
    name: null,
    id: 'sale-1',
    ts_ms: at('15:20'),
    arrived_ms: at('16:40'),
    time_certain: true,
    recorded_by: 'jude',
    by_owner: true,
    place: { shift_id: 'shift-1', attendant: 'ana' },
    device: null,
    payment: 'cash',
    method: null,
    reference: null,
    ref_source: null,
    ref_read: null,
    photo: 'none',
    receipt_amount: null,
    old_details: false,
    deleted_method: false,
    total: peso(6_000),
    lines: [],
    state: 'recorded',
    voids: [],
    can_request_void: false,
    owed: false,
    payments: [],
    photo_changes: [],
};

describe('a shift', () => {
    it('f013 AS6-2 the adjustment leads from the figures at closing to those now', () => {
        render(<ShiftSummaryCard shift={closed} tz="Asia/Manila" />);
        const list = screen.getByTestId('adjustment');
        const lines = [...list.querySelectorAll('dt')].map((dt) => [
            text(dt),
            text(dt.nextElementSibling!),
        ]);
        expect(lines).toEqual([
            ['Expected at closing', '₱1200.00'],
            ['9 sales arrived after closing', '+ ₱810.00'],
            ['1 void approved after closing', '− ₱90.00'],
            ['Expected now', '₱1920.00'],
            ['Difference now', '−₱20.00'],
        ]);
        expect(text()).toContain('Closed 3:00 PM · arrived 4:40 PM');

        cleanup();
        render(
            <ShiftSummaryCard
                shift={{ ...closed, adjustment: null }}
                tz="Asia/Manila"
            />,
        );
        expect(screen.queryByTestId('adjustment')).toBeNull();
    });

    it('f013 AS6-2 the closing figures add up, with what the shift took since beside them', () => {
        render(<ShiftSummaryCard shift={closed} tz="Asia/Manila" />);
        const figure = (label: RegExp) => {
            const dt = screen.getByText(label, { selector: 'dt' });

            return Array.from(dt.parentElement!.children, (el) => text(el));
        };

        expect(figure(/^Float/)).toEqual(['Float', '₱500.00']);
        expect(figure(/^Cash sales/)).toEqual([
            'Cash sales',
            '₱700.00',
            '₱1420.00 now.',
        ]);
        expect(figure(/^GCash sales/)).toEqual([
            'GCash sales',
            '₱300.00',
            'Not in the drawer.',
        ]);
        expect(figure(/^Expected in/)).toEqual([
            'Expected in the drawer',
            '₱1200.00',
        ]);
    });

    it('f015 a method that took money only before or only after the closing says so', () => {
        const maya = { id: 'm-maya', name: 'Maya', total: peso(4_000) };
        render(
            <ShiftSummaryCard
                shift={{ ...closed, methods: [maya] }}
                tz="Asia/Manila"
            />,
        );
        const figure = (label: RegExp) => {
            const dt = screen.getByText(label, { selector: 'dt' });

            return text(dt.parentElement!);
        };
        expect(figure(/^GCash sales/)).toBe(
            'GCash sales₱300.00None now. Not in the drawer.',
        );
        expect(figure(/^Maya sales/)).toBe(
            'Maya sales—₱40.00 now. Not in the drawer.',
        );
    });

    it('f013 AS6-1 AS6-3 names the times offline, the other shift and what was made after closing', () => {
        render(
            <ShiftShow
                shift={closed}
                sales={[]}
                after_closing={[sale]}
                not_paid={[]}
                earlier={[]}
                pending_at_close={[]}
                can_close={false}
            />,
        );
        expect(text()).toContain(
            'Counter tablet offline from 2:05 PM to 4:40 PM · 9 sales arrived later',
        );
        const other = screen.getByRole('link', { name: "jun's shift" });
        expect(other.getAttribute('href')).toBe('/shifts/shift-2');
        expect(text(other.parentElement!)).toBe(
            "Overlapped with jun's shift, 1:00 PM to 3:00 PM",
        );
        expect(screen.getByText('Made after closing')).toBeTruthy();
        expect(text()).toContain('Not in the expected cash');
        expect(text()).toContain('Made 3:20 PM · arrived 4:40 PM');
    });
});
