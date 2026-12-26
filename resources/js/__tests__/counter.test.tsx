import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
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
import { startingAsks } from '@/lib/asks';
import Counter from '@/pages/Counter';
import type { CounterMethod, OpenShift, Sale } from '@/types';

// The sale form (003 T053): a server error shows on its line, and the button cannot be
// pressed twice while a sale is on its way.

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    processing: false,
    posted: [] as { url: string; body: Record<string, unknown> }[],
    succeed: null as ((page: unknown) => void) | null,
}));

vi.mock('@/components/SalesTabs', () => ({ default: () => null }));

vi.mock('@inertiajs/react', async () => {
    const React = await import('react');

    return {
        Link: ({ children, ...rest }: React.ComponentProps<'a'>) => (
            <a {...rest}>{children}</a>
        ),
        usePage: () => ({
            props: {
                role: 'owner',
                currentShop: {
                    id: 'shop-1',
                    name: 'Main',
                    time_zone: 'Asia/Manila',
                    currency: 'PHP',
                },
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
                processing: state.processing,
                setData: (key: keyof T, value: unknown) =>
                    setAll((d) => ({ ...d, [key]: value })),
                transform: (fn: (d: T) => Record<string, unknown>) => {
                    transform.current = fn;
                },
                post: (
                    url: string,
                    options: { onSuccess?: (page: unknown) => void },
                ) => {
                    state.posted.push({ url, body: transform.current(data) });
                    state.succeed = options.onSuccess ?? null;
                },
                reset: () => setAll(initial),
            };
        },
    };
});

beforeAll(() => {
    // Radix Select asks for these, which jsdom lacks.
    Element.prototype.hasPointerCapture ??= () => false;
    Element.prototype.releasePointerCapture ??= () => {};
    Element.prototype.scrollIntoView ??= () => {};
});

beforeEach(() => {
    state.errors = {};
    state.processing = false;
    state.posted = [];
});
afterEach(cleanup);

const money = (minor: number) => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});
const unstocked = {
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
};
const items = [
    {
        id: 'wash',
        name: 'Wash',
        kind: 'washer' as const,
        price: money(6000),
        ...startingAsks('washer'),
        ...unstocked,
    },
    {
        id: 'dry',
        name: 'Dry',
        kind: 'dryer' as const,
        price: money(5000),
        ...startingAsks('dryer'),
        ...unstocked,
    },
    {
        id: 'soap',
        name: 'Detergent',
        kind: 'service' as const,
        price: money(1500),
        ...startingAsks('service'),
        ...unstocked,
    },
];
const gcash: CounterMethod = {
    id: 'm-gcash',
    version_id: 'v-gcash',
    name: 'GCash',
    asks_reference: true,
    number: '0917 555 0123',
    code: null,
};
const debit: CounterMethod = {
    id: 'm-card',
    version_id: 'v-card',
    name: 'Card',
    asks_reference: false,
    number: '0917 555 0124',
    code: null,
};

function sale(methods: CounterMethod[] = [debit, gcash]) {
    return render(
        <SaleForm
            shopId="shop-1"
            shiftId="s1"
            items={items}
            currency="PHP"
            methods={methods}
            names={['Ana', 'Mrs. Reyes']}
            photoLimit={{ bytes: 10, message: 'Too large.' }}
            submitKey="k1"
        />,
    );
}

/** The Counter with 40 Soap, 2 Bleach and no Starch on hand. */
function renderProducts() {
    const product = (id: string, name: string, on_hand: number) => ({
        ...items[2],
        kind: 'product' as const,
        icon: 'sachet',
        colour: 0,
        id,
        name,
        on_hand,
        low: on_hand < 5,
    });

    return render(
        <SaleForm
            shopId="shop-1"
            shiftId={null}
            items={[
                product('a', 'Soap', 40),
                product('b', 'Bleach', 2),
                product('c', 'Starch', 0),
            ]}
            currency="PHP"
            methods={[]}
            names={[]}
            photoLimit={{ bytes: 10, message: 'Too large.' }}
            submitKey="k1"
        />,
    );
}

const recordButton = () =>
    screen.getByRole<HTMLButtonElement>('button', { name: 'Record sale' });
const card = (name: string) =>
    within(
        screen.getByRole('region', { name: 'Items' }),
    ).getByRole<HTMLButtonElement>('button', {
        name: new RegExp(`^${name}`),
    });
const add = (name: string) => fireEvent.click(card(name));
const lines = () =>
    within(screen.getByRole('list', { name: 'This sale' })).getAllByRole(
        'listitem',
    );

const payBy = (name: string) =>
    act(() => {
        fireEvent.click(screen.getByRole('radio', { name }));
    });

describe('SaleForm', () => {
    it('f015 AS2-9 shows the code for the total of the sale', () => {
        const code = {
            kind: 'personal' as const,
            account_name: null,
            full_name: null,
            takes_amount: true,
        };
        sale([{ ...gcash, number: null, code }]);
        add('Dry');
        payBy('GCash');
        const source = () => screen.getByRole('img').getAttribute('src');
        expect(source()).toContain('amount_minor=5000&');
        add('Dry');
        expect(source()).toContain('amount_minor=10000&');
    });

    it('f015 AS6-6 shows the number with the total of the sale', () => {
        sale();
        add('Dry');
        payBy('GCash');
        const card = within(
            screen.getByRole('region', { name: 'Pay with GCash' }),
        );
        expect(card.getByText('0917 555 0123')).toBeTruthy();
        expect(card.getByText('₱50.00')).toBeTruthy();
    });

    it('sends the shown price and quantity of each item, and no machine', () => {
        sale();
        add('Wash');
        add('Detergent');
        fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));

        expect(state.posted).toEqual([
            {
                url: '/shops/shop-1/sales',
                body: {
                    shift_id: 's1',
                    submit_key: 'k1',
                    payment: 'cash',
                    version_id: null,
                    reference: null,
                    name: null,
                    lines: [
                        {
                            item_id: 'wash',
                            quantity: 1,
                            shown_minor: 6000,
                        },
                        {
                            item_id: 'soap',
                            quantity: 1,
                            shown_minor: 1500,
                        },
                    ],
                },
            },
        ]);
    });

    it('f014 AS1-3 takes a name for a wash, offering those in the queue', () => {
        sale();
        const field = () =>
            screen.queryByLabelText<HTMLInputElement>(
                'Name on the bag (optional)',
            );
        add('Detergent');
        expect(field()).toBeNull();
        add('Wash');
        fireEvent.change(field()!, { target: { value: 'rey' } });
        const offered = within(
            screen.getByRole('group', { name: 'Names in the queue' }),
        );
        expect(
            offered.getAllByRole('button').map((b) => b.textContent),
        ).toEqual(['Mrs. Reyes']);
        fireEvent.click(offered.getByRole('button'));
        expect(field()!.value).toBe('Mrs. Reyes');
        expect(
            screen.queryByRole('group', { name: 'Names in the queue' }),
        ).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));
        expect(state.posted[0].body).toMatchObject({ name: 'Mrs. Reyes' });
    });

    it('f014 AS1-3 sends no name once the wash is taken out', () => {
        sale();
        add('Detergent');
        add('Wash');
        fireEvent.change(screen.getByLabelText('Name on the bag (optional)'), {
            target: { value: 'Ana' },
        });
        fireEvent.click(screen.getByRole('button', { name: 'Remove Wash' }));
        fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));
        expect(state.posted[0].body).toMatchObject({ name: null });
    });

    it('f014 AS1-2 shows the number to write on the bag after the sale', () => {
        sale();
        add('Wash');
        fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));
        act(() =>
            state.succeed?.({
                props: { submit_key: 'k2' },
                flash: { order: { id: 'order-1', number: 27, name: 'Ana' } },
            }),
        );
        const sheet = screen.getByRole('dialog', { name: 'Order' });
        expect(within(sheet).getByText('27')).toBeTruthy();
        expect(within(sheet).getByText('Ana')).toBeTruthy();
        expect(within(sheet).getByText('Write 27 on the bag.')).toBeTruthy();
        fireEvent.click(
            within(sheet).getByRole('button', { name: 'Leave it waiting' }),
        );
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('shows a server error on its line', () => {
        state.errors = {
            'lines.0.item_id': 'Price changed from ₱60.00 to ₱70.00.',
            _code: 'price_changed',
        };
        sale();
        add('Wash');
        const [line] = lines();
        expect(
            within(line).getByText('Price changed from ₱60.00 to ₱70.00.'),
        ).toBeTruthy();
    });

    it('asks for the reference only for a method that asks for one', () => {
        sale();
        expect(screen.queryByLabelText(/reference/i)).toBeNull();
        payBy('Card');
        expect(screen.queryByLabelText(/reference/i)).toBeNull();
        payBy('GCash');
        expect(screen.getByLabelText('GCash reference number')).toBeTruthy();
    });

    it('f015 offers cash first, then the shop’s methods', () => {
        sale();
        expect(screen.getAllByRole('radio').map((r) => r.textContent)).toEqual([
            'Cash',
            'Card',
            'GCash',
        ]);
    });

    it('f015 has no payment choice when the shop takes only cash', () => {
        sale([]);
        expect(screen.queryByRole('radio')).toBeNull();
        expect(screen.queryByText('Payment')).toBeNull();
    });

    it('f015 sends the version it showed, and no reference that was not asked for', () => {
        sale();
        add('Detergent');
        payBy('GCash');
        fireEvent.change(screen.getByLabelText('GCash reference number'), {
            target: { value: '10293847' },
        });
        payBy('Card');
        fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));
        expect(state.posted[0].body).toMatchObject({
            payment: 'method',
            version_id: 'v-card',
            reference: null,
        });
    });

    it('f011 AS4-1 adds an item with a tap, and one more of it with the next', () => {
        sale();
        expect(screen.getByText('Pick an item to start.')).toBeTruthy();
        add('Detergent');
        add('Detergent');
        expect(lines()).toHaveLength(1);
        expect(card('Detergent').textContent).toContain('2');
        expect(
            (screen.getByLabelText('Quantity') as HTMLInputElement).value,
        ).toBe('2');

        add('Wash');
        add('Wash');
        expect(lines()).toHaveLength(2);
        expect(card('Wash').textContent).toContain('2');
    });

    it('f011 AS4-1 shows the total of what is in the sale', () => {
        sale();
        const total = () => screen.getByRole('status').textContent;
        expect(total()).toContain('₱0.00');
        add('Wash');
        add('Detergent');
        fireEvent.change(screen.getAllByLabelText('Quantity')[1], {
            target: { value: '80' },
        });
        expect(total()).toContain('₱1,260.00');
    });

    it('f011 AS4-1 says how many of a product are left, and when that is low', () => {
        renderProducts();
        expect(card('Soap').textContent).toContain('40 on hand');
        expect(card('Bleach').textContent).toContain('Low · 2 left');
        expect(card('Starch').textContent).toContain('None on hand');
    });

    it('f010 AS3-3 a product is sold until none is left', () => {
        renderProducts();
        expect(card('Starch').disabled).toBe(true);
        add('Bleach');
        add('Bleach');
        expect(card('Bleach').disabled).toBe(true);

        const more = screen.getByRole('button', {
            name: 'One more',
        }) as HTMLButtonElement;
        expect(more.disabled).toBe(true);
        expect(recordButton().disabled).toBe(false);
    });

    it('f010 AS3-3 more than there is can be typed but not recorded', () => {
        renderProducts();
        add('Bleach');
        fireEvent.change(screen.getByLabelText('Quantity'), {
            target: { value: '3' },
        });
        expect(screen.getByText('Only 2 Bleach left')).toBeTruthy();
        expect(recordButton().disabled).toBe(true);
    });

    it('disables the button while the sale is on its way', () => {
        state.processing = true;
        sale();
        const button = screen.getByRole('button', {
            name: 'Recording…',
        }) as HTMLButtonElement;
        expect(button.disabled).toBe(true);
    });
});

const juns: OpenShift = {
    id: 'shift-9',
    attendant: 'jun',
    opened_ms: Date.UTC(2026, 11, 24, 1),
    others: [],
};

function counter(
    open_shift: OpenShift | null,
    submit_key = 'k1',
    more: {
        sales?: Sale[];
        methods?: CounterMethod[];
        recording_stopped?: boolean;
    } = {},
) {
    return (
        <Counter
            open_shift={open_shift}
            items={items}
            families={[]}
            methods={more.methods ?? [gcash]}
            sales={more.sales ?? []}
            order_names={[]}
            photo_limit={{ bytes: 10, message: 'Too large.' }}
            submit_key={submit_key}
            recording_stopped={more.recording_stopped ?? false}
        />
    );
}

const record = () =>
    fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));

const owners: Sale = {
    order: { id: 'order-1', number: 27, name: null },
    name: null,
    id: 'sale-1',
    ts_ms: Date.UTC(2026, 11, 24, 2),
    arrived_ms: Date.UTC(2026, 11, 24, 2),
    time_certain: true,
    recorded_by: 'jude',
    by_owner: true,
    place: { shift_id: 'shift-9', attendant: 'jun' },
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
    total: money(9500),
    lines: [],
    state: 'recorded',
    voids: [],
    can_request_void: false,
    owed: false,
    payments: [],
    photo_changes: [],
};

describe('Counter', () => {
    it('f011 AS1-4 says where the sale goes, and has no shift to open or close', () => {
        const { rerender } = render(counter(juns));
        expect(screen.getByText("Goes into jun's open shift.")).toBeTruthy();

        rerender(counter(null));
        expect(
            screen.getByText('No shift open. It goes under your name.'),
        ).toBeTruthy();
        expect(screen.queryByRole('button', { name: /shift/i })).toBeNull();
    });

    it('f013 AS6-3 names the shift it uses when two are open', () => {
        render(counter({ ...juns, others: ['ana'] }));
        expect(screen.getByText("Goes into jun's open shift.")).toBeTruthy();
        expect(
            screen.getByText("The first opened. Also open: ana's."),
        ).toBeTruthy();
    });

    it('f011 AS1-4 lists today’s sales with the shift each is in', () => {
        const alone = { ...owners, id: 'sale-2', place: null };
        render(counter(juns, 'k1', { sales: [owners, alone] }));
        expect(screen.getByText("In jun's shift")).toBeTruthy();
        expect(screen.getAllByText('Order 27')).toHaveLength(2);
        expect(screen.getByText('No shift')).toBeTruthy();
    });

    it('f011 AS1-5 keeps the sale and its key when the shift changed, and sends it to the new place', () => {
        const { rerender } = render(counter(juns, 'k1'));
        add('Detergent');
        fireEvent.click(screen.getByRole('button', { name: 'One more' }));
        payBy('GCash');
        fireEvent.change(screen.getByLabelText(/gcash reference/i), {
            target: { value: 'GC20261224' },
        });
        record();

        const refusal =
            "jun's shift has closed. This sale will go under your name with no shift. Record it again to confirm.";
        state.errors = { _code: 'sale_place_changed', _form: refusal };
        rerender(counter(null, 'k2'));
        expect(screen.getByRole('alert').textContent).toContain(refusal);
        expect(
            screen.getByText('No shift open. It goes under your name.'),
        ).toBeTruthy();
        record();

        const [first, second] = state.posted.map((p) => p.body);
        expect(first).toMatchObject({
            shift_id: 'shift-9',
            submit_key: 'k1',
            payment: 'method',
            version_id: 'v-gcash',
            reference: 'GC20261224',
            lines: [{ item_id: 'soap', quantity: 2 }],
        });
        expect(second).toEqual({ ...first, shift_id: null });
    });

    it('f015 a method changed since is used as it is now, and one switched off must be picked again', () => {
        const { rerender } = render(counter(null));
        add('Detergent');
        payBy('GCash');
        rerender(
            counter(null, 'k1', {
                methods: [{ ...gcash, version_id: 'v-gcash-2' }],
            }),
        );
        record();
        expect(state.posted[0].body).toMatchObject({
            version_id: 'v-gcash-2',
        });

        rerender(counter(null, 'k1', { methods: [] }));
        const button = screen.getByRole('button', {
            name: 'Record sale',
        }) as HTMLButtonElement;
        expect(button.disabled).toBe(true);
        payBy('Cash');
        expect(button.disabled).toBe(false);
    });

    it('f011 AS1-5 takes a new key only after a sale is stored', () => {
        const { rerender } = render(counter(null, 'k1'));
        add('Detergent');
        record();
        act(() => state.succeed?.({ props: { submit_key: 'k2' }, flash: {} }));
        rerender(counter(null, 'k2'));
        expect(screen.getByText('Pick an item to start.')).toBeTruthy();
        add('Detergent');
        record();
        expect(state.posted.map((p) => p.body.submit_key)).toEqual([
            'k1',
            'k2',
        ]);
    });

    it('f011 AS1-1 cannot record while history failed its check', () => {
        render(counter(null, 'k1', { recording_stopped: true }));
        expect(
            screen.getByText('Sales cannot be recorded right now'),
        ).toBeTruthy();
        add('Detergent');
        const button = screen.getByRole('button', {
            name: 'Record sale',
        }) as HTMLButtonElement;
        expect(button.disabled).toBe(true);
    });
});
