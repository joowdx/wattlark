import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import SaleForm from '@/components/SaleForm';
import SaleList from '@/components/SaleList';
import { startingAsks } from '@/lib/asks';
import { lineLike } from '@/lib/packages';
import HeldRecords from '@/pages/HeldRecords';
import VoidRequests from '@/pages/VoidRequests';
import type {
    CounterItem,
    HeldRecordRow,
    PackagePart,
    Sale,
    SaleLine,
    SalePart,
} from '@/types';

// Packages at the owner's Counter (018 US2), and what was in them wherever a sale is listed.

const state = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
    posted: [] as Record<string, unknown>[],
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

const money = (minor: number) => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});

/** The text with plain spaces. */
const text = (el: Element) => (el.textContent ?? '').replaceAll(/\s+/g, ' ');

const sold = (
    id: string,
    kind: CounterItem['kind'],
    name: string,
    pesos: number,
    more: Partial<CounterItem> = {},
): CounterItem => ({
    id,
    kind,
    name,
    price: money(pesos * 100),
    ...startingAsks(kind),
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
    ...more,
});
const one = (id: string, quantity = 1): PackagePart => ({
    name: null,
    quantity,
    items: [id],
    usual: id,
});
const packaged = (
    id: string,
    name: string,
    pesos: number,
    parts: PackagePart[],
) => sold(id, 'package', name, pesos, { icon: 'package', colour: 7, parts });
const product = (id: string, name: string, pesos: number) =>
    sold(id, 'product', name, pesos, {
        icon: 'sachet',
        colour: 0,
        unit: 'sachet',
        on_hand: 9,
        low: false,
    });

const DETERGENT: PackagePart = {
    name: 'Detergent',
    quantity: 1,
    items: ['ariel', 'surf'],
    usual: 'surf',
};
const FULL = packaged('full', 'Full', 180, [
    one('wash', 2),
    one('dry'),
    DETERGENT,
]);
const STANDARD = packaged('standard', 'Standard', 130, [
    one('wash'),
    one('dry'),
]);
const SOAPS = packaged('soaps', 'Soaps', 40, [one('ariel'), one('surf')]);
const MACHINES = [
    sold('wash', 'washer', 'Wash', 60),
    sold('dry', 'dryer', 'Dry', 60),
];
const OTHERS = [
    sold('folding', 'service', 'Folding', 30),
    product('ariel', 'Ariel', 20),
    product('surf', 'Surf', 12),
];

// As the server sends them: packages after washing and drying, by name.
const form = (...packages: CounterItem[]) => (
    <SaleForm
        shopId="shop-1"
        shiftId="s1"
        items={[...MACHINES, ...packages, ...OTHERS]}
        currency="PHP"
        methods={[]}
        names={[]}
        photoLimit={{ bytes: 10, message: 'Too large.' }}
        submitKey="k1"
    />
);
const counter = () => render(form(FULL, SOAPS, STANDARD));

const cards = () =>
    within(screen.getByRole('region', { name: 'Items' })).getAllByRole(
        'button',
    );
const add = (name: string) =>
    fireEvent.click(cards().find((c) => c.textContent?.startsWith(name))!);
const lines = () =>
    within(screen.getByRole('list', { name: 'This sale' })).getAllByRole(
        'listitem',
    );
const record = () => {
    fireEvent.click(screen.getByRole('button', { name: /^Record/ }));

    return state.posted.at(-1)!;
};

describe('packages at the Counter', () => {
    it('f018 AS2-1 come after washing and drying, by name, each with its price and what is in it', () => {
        counter();
        expect(cards().slice(0, 6).map(text)).toEqual([
            'Wash₱60.00',
            'Dry₱60.00',
            'Full₱180.002 × Wash, Dry, Surf',
            'Soaps₱40.00Ariel, Surf',
            'Standard₱130.00Wash, Dry',
            'Folding₱30.00',
        ]);
    });

    it('f018 AS2-2 are one line at their price, with what is in one under the name', () => {
        counter();
        add('Full');
        add('Full');
        expect(lines()).toHaveLength(1);
        expect(text(lines()[0])).toContain('Full₱360.00');
        expect(text(lines()[0])).toContain('2 × Wash, Dry');
        expect(text(cards()[2])).toContain('2 in this sale');
        expect(text(screen.getByRole('status'))).toContain('₱360.00');
    });

    it('f018 AS2-2 are sent with each item that is in one, the usual one of a choice', () => {
        counter();
        add('Full');
        add('Full');
        add('Folding');
        expect(record().lines).toEqual([
            {
                item_id: 'full',
                quantity: 2,
                shown_minor: 18_000,
                parts: [
                    { item_id: 'wash', quantity: 2 },
                    { item_id: 'dry', quantity: 1 },
                    { item_id: 'surf', quantity: 1 },
                ],
            },
            { item_id: 'folding', quantity: 1, shown_minor: 3_000 },
        ]);
    });

    it('f018 AS2-3 have no control for a fixed part or the price', () => {
        counter();
        add('Standard');
        const line = within(lines()[0]);
        expect(
            line
                .getAllByRole('button')
                .map((b) => b.getAttribute('aria-label')),
        ).toEqual(['Remove Standard', 'One more']);
        expect(line.getAllByRole('textbox')).toHaveLength(1);
        expect(line.queryByRole('combobox')).toBeNull();
    });

    it('f018 AS2-4 leave an item that is in one a line of its own', () => {
        counter();
        add('Standard');
        add('Wash');
        expect(lines()).toHaveLength(2);
        expect(text(lines()[1])).toContain('Wash₱60.00');
    });

    it('f018 AS2-6 take a name and Pay later when the only wash is in one', () => {
        counter();
        add('Standard');
        fireEvent.change(screen.getByLabelText('Name on the bag (optional)'), {
            target: { value: 'Ana' },
        });
        fireEvent.click(screen.getByRole('radio', { name: 'Pay later' }));
        expect(record()).toMatchObject({ payment: 'later', name: 'Ana' });
    });

    it('f018 AS2-6 take neither when no wash or dry is in one', () => {
        counter();
        add('Soaps');
        expect(
            screen.queryByLabelText('Name on the bag (optional)'),
        ).toBeNull();
        expect(screen.queryByRole('radio', { name: 'Pay later' })).toBeNull();
    });

    it('f018 AS2-10 say under the line that they changed, and show what is in them now', () => {
        const { rerender } = render(form(STANDARD));
        add('Standard');
        const changed = 'What is in Standard changed. Check the sale again.';
        state.errors = { 'lines.0.item_id': changed, _code: 'price_changed' };
        rerender(
            form({
                ...STANDARD,
                price: money(15_000),
                parts: [...STANDARD.parts!, one('folding')],
            }),
        );
        const [line] = lines();
        expect(within(line).getByRole('alert').textContent).toBe(changed);
        expect(text(line)).toContain('Standard₱150.00');
        expect(text(line)).toContain('Wash, Dry, Folding');
        expect(record().lines).toEqual([
            {
                item_id: 'standard',
                quantity: 1,
                shown_minor: 15_000,
                parts: [
                    { item_id: 'wash', quantity: 1 },
                    { item_id: 'dry', quantity: 1 },
                    { item_id: 'folding', quantity: 1 },
                ],
            },
        ]);
    });

    it('f018 AS2-10 keep their line when their parts changed', () => {
        const { rerender } = render(form(FULL));
        add('Full');
        rerender(form({ ...FULL, parts: [one('folding'), DETERGENT] }));
        add('Full');
        expect(lines()).toHaveLength(1);
        expect(within(lines()[0]).getByText('Folding')).toBeTruthy();
    });

    it('show under the line why the server cannot take their parts', () => {
        state.errors = { 'lines.0.parts': 'Pick an item from the price list.' };
        counter();
        add('Standard');
        expect(within(lines()[0]).getByRole('alert').textContent).toBe(
            'Pick an item from the price list.',
        );
    });

    it('f018 FR-013 are apart in a sale when their picks are', () => {
        const ariel = { item_id: 'full', picks: ['ariel'] };
        const surf = { item_id: 'full', picks: ['surf'] };
        expect(lineLike([ariel, surf], FULL, ['surf'])).toBe(surf);
        expect(lineLike([ariel], FULL, ['surf'])).toBeUndefined();
        expect(lineLike([ariel], STANDARD, [])).toBeUndefined();
    });
});

/** Of a held line that asked for no photo. */
const NOTHING = { photos: 0, no_photo: null, photo_missing: false };

const part = (
    item_name: string,
    item_kind: SalePart['item_kind'],
    choice: string | null = null,
): SalePart => ({
    item_id: item_name.toLowerCase(),
    item_name,
    item_kind,
    icon: null,
    colour: null,
    quantity: 1,
    unit_price: money(6_000),
    choice,
    no_photo: null,
    photos: [],
});
const IN_FULL = [
    part('Wash', 'washer'),
    part('Dry', 'dryer'),
    part('Surf', 'product', 'Detergent'),
];
const line = (
    item_name: string,
    item_kind: SaleLine['item_kind'],
    minor: number,
    parts: SalePart[] = [],
): SaleLine => ({
    item_name,
    item_kind,
    icon: null,
    colour: null,
    quantity: 1,
    unit_price: money(minor),
    line_total: money(minor),
    no_photo: null,
    photos: [],
    parts,
    add_ons: [],
});
const SALE: Sale = {
    id: 'sale-1',
    order: null,
    name: null,
    ts_ms: 1_765_000_000_000,
    arrived_ms: 1_765_000_000_000,
    time_certain: true,
    recorded_by: 'ana',
    by_owner: false,
    place: null,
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
    total: money(34_000),
    lines: [
        line('Full', 'package', 18_000, IN_FULL),
        line('Folding', 'service', 3_000),
        line('Standard', 'package', 13_000, IN_FULL.slice(0, 2)),
    ],
    state: 'recorded',
    voids: [],
    can_request_void: false,
    owed: false,
    payments: [],
    photo_changes: [],
};

describe('what was in the packages of a sale', () => {
    const inside = (name: string) => {
        const list = screen.getByRole('list', { name });

        return {
            said: within(list).getAllByRole('listitem').map(text),
            drawn: [
                ...list.querySelectorAll<HTMLElement>('[data-picture]'),
            ].map((picture) => picture.dataset.picture),
        };
    };

    it('f018 AS5-6 is a list under the line of each, with their pictures', () => {
        render(<SaleList sales={[SALE]} tz="Asia/Manila" />);
        expect(inside('In Full')).toEqual({
            said: ['Wash× 1', 'Dry× 1', 'Surf× 1'],
            drawn: ['washer', 'dryer', 'product'],
        });
        expect(inside('In Standard').said).toEqual(['Wash× 1', 'Dry× 1']);
        expect(screen.queryByRole('list', { name: 'In Folding' })).toBeNull();
    });

    it('f018 AS5-6 says that it is of each when there were more of one', () => {
        const two = {
            ...line('Full', 'package', 18_000, IN_FULL),
            quantity: 2,
        };
        render(
            <SaleList sales={[{ ...SALE, lines: [two] }]} tz="Asia/Manila" />,
        );
        expect(inside('In each Full').said).toEqual([
            'In each',
            'Wash× 1',
            'Dry× 1',
            'Surf× 1',
        ]);
    });

    it('f018 AS5-6 is under the line of each in a held record', () => {
        const record: HeldRecordRow = {
            id: 'rec-1',
            kind: 'sale',
            reason: 'cannot_store',
            attendant: 'ana',
            device: 'Counter tablet',
            made_ms: SALE.ts_ms,
            time_certain: true,
            arrived_ms: SALE.ts_ms,
            content: {
                type: 'sale',
                payment: 'cash',
                sale_id: null,
                order_number: null,
                name: null,
                name_missing: false,
                method: null,
                reference: null,
                ref_source: null,
                ref_read: null,
                photo: 'none',
                receipt_amount: null,
                old_details: false,
                deleted_method: false,
                total: money(18_000),
                lines: [
                    {
                        name: 'Full',
                        quantity: 1,
                        unit_price: money(18_000),
                        ...NOTHING,
                        parts: IN_FULL.map((p) => ({ ...p, ...NOTHING })),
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
        };
        render(<HeldRecords open={[record]} decided={[]} />);
        expect(screen.getAllByRole('listitem').map(text)).toContain(
            '1 × Full, ₱180.00 each1 × Wash, 1 × Dry, 1 × Surf',
        );
    });

    it('f018 AS5-6 is under the title of a void request, a line for each package', () => {
        render(
            <VoidRequests
                requests={[
                    {
                        id: 'req-1',
                        reason: 'wrong item',
                        requested_by: 'ana',
                        device: null,
                        requested_ms: SALE.ts_ms,
                        arrived_ms: SALE.ts_ms,
                        time_certain: true,
                        decision: null,
                        after_close: false,
                        payment: null,
                        sale: SALE,
                        shift_id: null,
                    },
                ]}
            />,
        );
        const [row] = screen.getAllByRole('listitem');
        const said = [...row.querySelectorAll('p')].map(text);
        const first = said.indexOf('Full: 1 × Wash, 1 × Dry, 1 × Surf');
        expect(first).toBeGreaterThanOrEqual(0);
        expect(said[first + 1]).toBe('Standard: 1 × Wash, 1 × Dry');
        expect(said[first + 2]).toMatch(/^Sold /);
    });
});
