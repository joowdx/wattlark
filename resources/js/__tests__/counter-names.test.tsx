import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import { startingAsks, strictest } from '@/lib/asks';
import type { Asks, CounterItem, PackagePart, Sale } from '@/types';

// The one name on the bag that a sale asks for at the Counter (021 US3).

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    posted: [] as Record<string, unknown>[],
}));

vi.mock('@inertiajs/react', async () => {
    const React = await import('react');

    return {
        Link: ({ children, ...rest }: ComponentProps<'a'>) => (
            <a {...rest}>{children}</a>
        ),
        usePage: () => ({
            props: { role: 'owner', currentShop: { id: 'shop-1' } },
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
                post: () => state.posted.push(transform.current(data)),
                reset: () => setAll(initial),
            };
        },
    };
});

beforeEach(() => {
    state.errors = {};
    state.posted = [];
});
afterEach(cleanup);

const money = (minor: number) => ({ minor, text: `₱${minor / 100}` });
const item = (
    name: string,
    kind: CounterItem['kind'],
    asks_name: Asks,
    parts?: PackagePart[],
): CounterItem => ({
    id: name,
    name,
    kind,
    price: money(5_000),
    ...startingAsks(kind),
    tracked: false,
    asks_name,
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
    parts,
});
const one = (id: string): PackagePart => ({
    name: null,
    quantity: 1,
    items: [id],
    usual: id,
});
const ITEMS = [
    item('Wash', 'washer', 'optional'),
    item('Quiet wash', 'washer', 'no'),
    item('Shoes', 'service', 'required'),
    item('Ironing', 'service', 'no'),
    item('Fresh pair', 'package', 'no', [one('Shoes'), one('Ironing')]),
    item('Plain pair', 'package', 'no', [one('Ironing')]),
];

const show = () =>
    render(
        <SaleForm
            shopId="shop-1"
            shiftId={null}
            items={ITEMS}
            currency="PHP"
            methods={[]}
            names={['Ana']}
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
const field = () =>
    screen.queryByLabelText<HTMLInputElement>(/^Name on the bag/);
const label = () => field()?.labels?.[0].textContent;
const record = () =>
    fireEvent.click(screen.getByRole('button', { name: 'Record sale' }));

describe('the name on the bag at the Counter', () => {
    it('f021 AS3-5 the strictest choice counts, in any order', () => {
        expect(strictest([])).toBe('no');
        expect(strictest(['no', 'optional'])).toBe('optional');
        expect(strictest(['required', 'no', 'optional'])).toBe('required');
    });

    it('f021 AS3-5 is hidden while nothing asks for it, also for a wash', () => {
        show();
        add('Ironing');
        add('Quiet wash');
        add('Plain pair');
        expect(field()).toBeNull();
        record();
        expect(state.posted[0]).toMatchObject({ name: null });
    });

    it('f021 AS3-5 one field follows the strictest line', () => {
        show();
        add('Wash');
        expect(label()).toBe('Name on the bag (optional)');
        expect(field()!.required).toBe(false);
        add('Shoes');
        expect(label()).toBe('Name on the bag');
        expect(field()!.required).toBe(true);
        fireEvent.click(screen.getByRole('button', { name: 'Remove Shoes' }));
        expect(label()).toBe('Name on the bag (optional)');
    });

    it('f021 AS3-5 what is in a package asks too', () => {
        show();
        add('Fresh pair');
        expect(label()).toBe('Name on the bag');
    });

    it('f021 AS3-5 sends the name of a sale that makes no order', () => {
        show();
        add('Shoes');
        fireEvent.change(field()!, { target: { value: ' Ana ' } });
        record();
        expect(state.posted[0]).toMatchObject({ name: 'Ana' });
    });

    it('f021 AS3-5 says at the field that the name is missing', () => {
        state.errors = { name: 'Type the name on the bag.' };
        show();
        add('Shoes');
        expect(field()!.getAttribute('aria-invalid')).toBe('true');
        expect(screen.getAllByText('Type the name on the bag.')).toHaveLength(
            1,
        );
    });
});

const SALE: Sale = {
    id: 's1',
    order: null,
    name: null,
    ts_ms: 1_793_410_000_000,
    arrived_ms: 1_793_410_000_000,
    time_certain: true,
    recorded_by: 'Ben',
    by_owner: false,
    place: null,
    device: null,
    payment: 'cash',
    method: null,
    reference: null,
    ref_source: null,
    old_details: false,
    deleted_method: false,
    total: money(5_000),
    lines: [],
    state: 'recorded',
    voids: [],
    can_request_void: false,
    owed: false,
    payments: [],
    photo_changes: [],
} as unknown as Sale;

describe('the name in an opened sale', () => {
    const list = (sale: Partial<Sale>) =>
        render(<SaleList sales={[{ ...SALE, ...sale }]} tz="Asia/Manila" />);

    it('f021 AS3-5 is there without an order', () => {
        list({ name: 'Ana' });
        expect(screen.getByText('Name on the bag: Ana')).toBeTruthy();
    });

    it('f021 AS3-5 is with the order when there is one', () => {
        list({ order: { id: 'o1', number: 27, name: 'Ana' } });
        expect(screen.getByRole('link', { name: /27.*Ana/ })).toBeTruthy();
        expect(screen.queryByText(/^Name on the bag/)).toBeNull();
    });

    it('f021 AS3-5 says nothing once the name is erased', () => {
        list({});
        expect(screen.queryByText(/^Name on the bag/)).toBeNull();
    });
});
