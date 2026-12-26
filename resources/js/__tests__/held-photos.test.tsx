import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import HeldRecordCard from '@/components/HeldRecordCard';
import type { HeldContent, HeldRecordRow } from '@/types';

// What a held sale has of what its services asked for (021 US2, contracts/owner-web.md "An order and
// a sale").

vi.mock('@inertiajs/react', () => ({
    Link: 'a',
    usePage: () => ({
        props: { currentShop: { id: 's1', time_zone: 'Asia/Manila' } },
    }),
    useForm: () => ({
        data: { reason: '', with_waiting: false },
        errors: {},
        setData: () => {},
    }),
}));

afterEach(cleanup);

type HeldSale = Extract<HeldContent, { type: 'sale' }>;
type Line = HeldSale['lines'][number];

const peso = { minor: 25_000, text: '₱250.00' };
const line = (more: Partial<Line> = {}): Line => ({
    name: 'Shoe cleaning',
    quantity: 1,
    unit_price: peso,
    parts: [],
    photos: 0,
    no_photo: null,
    photo_missing: false,
    add_ons: [],
    ...more,
});
const part = (more: Partial<Line['parts'][number]>) => ({
    item_id: 'shoes',
    item_name: 'Shoe cleaning',
    quantity: 1,
    photos: 0,
    no_photo: null,
    photo_missing: false,
    ...more,
});

const DECISION: HeldRecordRow['decision'] = {
    outcome: 'accept',
    reason: 'Asked ana',
    by: 'maria',
    ts_ms: 2,
};

const show = (
    lines: Line[],
    sale: Partial<HeldSale> = {},
    decision: HeldRecordRow['decision'] = null,
) =>
    render(
        <HeldRecordCard
            record={{
                id: 'rec-1',
                kind: 'sale',
                reason: 'cannot_store',
                attendant: 'ana',
                device: 'Counter tablet',
                made_ms: 0,
                time_certain: true,
                arrived_ms: 1,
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
                    total: peso,
                    lines,
                    adds_to: null,
                    add_ons: [],
                    ...sale,
                },
                raw: null,
                clash: null,
                wrong_price: null,
                wrong_parts: null,
                belongs_to: null,
                waiting: 0,
                decision,
            }}
        />,
    );

/** The lines of the sale, as they read. */
const said = () =>
    screen
        .getAllByRole('listitem')
        .slice(1) // The record itself is one too.
        .map((l) => l.textContent?.replaceAll(/\s+/g, ' '));

describe('a held sale of a service that asks', () => {
    it('f021 AS2-7 says how many photos each line has, which come after the decision', () => {
        const lines = [line({ photos: 2 }), line({ photos: 1 }), line()];
        show(lines);
        const [two, one, none] = said();
        expect(two).toContain('2 photos, not sent yet');
        expect(one).toContain('1 photo, not sent yet');
        expect(none).not.toContain('photo');

        cleanup();
        show(lines, {}, DECISION);
        expect(screen.getByText('2 photos')).toBeTruthy();
        expect(screen.queryByText(/not sent yet/)).toBeNull();
    });

    it('f021 AS2-1 says that a required photo is missing, in a package too', () => {
        show([
            line({ photo_missing: true }),
            line({
                name: 'Fresh pair',
                parts: [part({ photo_missing: true }), part({ photos: 3 })],
            }),
        ]);
        const [shoes, pair] = said();
        expect(shoes).toContain('No photo, though one was required');
        expect(pair).toContain('No photo, though one was required');
        expect(pair).toContain('3 photos, not sent yet');
    });

    it('f021 AS2-8 says why there is no photo', () => {
        show([line({ no_photo: 'camera' }), line({ no_photo: 'space' })]);
        const [camera, space] = said();
        expect(camera).toContain('No photo: camera did not work');
        expect(space).toContain('No photo: tablet was full');
    });

    it('f021 FR-012 says that a required name is missing, until it is decided', () => {
        const words = 'No name, though one was required';
        show([line()], { name_missing: true });
        expect(screen.getByText(words)).toBeTruthy();

        // By then the name of an accepted one may be erased.
        cleanup();
        show([line()], { name_missing: true }, DECISION);
        expect(screen.queryByText(words)).toBeNull();
    });

    it('f021 AS3-1 shows the name on the bag of a sale without an order', () => {
        show([line()], { name: 'Ana' });
        expect(screen.getByText('Name on the bag: Ana')).toBeTruthy();
    });
});

describe('a change of a photo that waits', () => {
    type Change = Extract<HeldContent, { type: 'photos' }>;

    const waits = (of: Partial<Change> = {}) =>
        render(
            <HeldRecordCard
                record={{
                    id: 'rec-2',
                    kind: 'photos',
                    reason: 'cannot_store',
                    attendant: 'ana',
                    device: 'Counter tablet',
                    made_ms: Date.UTC(2026, 11, 25, 2),
                    time_certain: true,
                    arrived_ms: Date.UTC(2026, 11, 25, 2),
                    content: {
                        type: 'photos',
                        order: { id: 'o253', number: 253, name: null },
                        change: 'added',
                        item: 'Helmet cleaning 1',
                        ...of,
                    },
                    raw: null,
                    clash: null,
                    wrong_price: null,
                    wrong_parts: null,
                    belongs_to: null,
                    waiting: 0,
                    decision: null,
                }}
            />,
        );

    it.each([
        ['added', 'Photo added to Helmet cleaning 1 of order 253'],
        ['replaced', 'Photo of Helmet cleaning 1 of order 253 replaced'],
        ['removed', 'Photo removed from Helmet cleaning 1 of order 253'],
    ] as const)(
        'f021 AS5-5 says what was %s, by whom and when',
        (change, words) => {
            const { container } = waits({ change });
            expect(container.textContent).toContain(words);
            expect(container.textContent).toContain('ana');
            expect(container.textContent).toContain('10:00');
        },
    );

    it.each([
        ['photos_locked', 'The work had already started.'],
        ['photo_changed', 'This photo was already changed.'],
        ['photos_full', 'This item already had 5 photos.'],
        ['photo_needed', 'It was the only photo of an item that needs one.'],
        ['sale_voided', 'The sale was voided.'],
    ] as const)('f021 AS5-5 says why it waits: %s', (why, words) => {
        const { container } = waits({ why });
        expect(container.textContent).toContain(words);
        expect(container.textContent).not.toContain('could not read');
        expect(container.textContent).not.toContain('Undo the start first');
    });

    it('f021 AS5-5 says to undo a start that still stands', () => {
        const { container } = waits({ why: 'photos_locked', undo_first: true });
        expect(container.textContent).toContain(
            'The work had already started. Undo the start first, then accept.',
        );
    });
});

describe('a held payment', () => {
    it('f026 AS1-7 says how it was paid as before, and is not one to open or tick', () => {
        show([], {
            payment: 'method',
            method: { id: 'm-gcash', name: 'GCash' },
            reference: '204615',
            ref_source: 'typed',
        });

        expect(screen.getByText(/GCash.*204615/)).toBeTruthy();
        expect(screen.getByText('Typed')).toBeTruthy();
        expect(screen.queryByRole('button', { name: /GCash/ })).toBeNull();
        expect(screen.queryByRole('checkbox', { name: /Received/ })).toBeNull();
    });
});
