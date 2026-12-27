import { describe, expect, it } from 'vitest';
import { photosOf } from '@/lib/orderThings';
import { boughtTogether } from '@/lib/queue';
import { photosUntil, rowNames, shownOf } from '@/lib/queueParts';
import type {
    OrderRow,
    ServicePhoto,
    SoldAddOn,
    SoldItem,
    SoldPackage,
    Thing,
} from '@/types';
import { bought, partOf, SERVICES, thingNow } from './queueRows';

// What add-ons change of an order's photos and services (024 AS2-10), as `SoldItem::photo_asked` and
// `is_followed` in src/models/sale/sold_items.rs.

const photo = (id: string, piece = 1): ServicePhoto => ({
    id,
    piece,
    sha256: id.repeat(64),
    taken_ms: 0,
    time_certain: true,
    state: 'here',
    erased_ms: null,
});
const addOn = (piece: number, more: Partial<SoldAddOn> = {}): SoldAddOn => ({
    piece,
    item_id: 'sole',
    item_name: 'Sole Unyellowing',
    item_kind: 'service',
    icon: null,
    colour: null,
    quantity: 1,
    queue_id: null,
    tracked: false,
    asks_photo: 'no',
    no_photo: null,
    ...more,
});
const cleaning = (more: Partial<SoldItem> = {}) =>
    bought('service', 'Deep Cleaning', { quantity: 2, ...more });
const care = (more: Partial<SoldPackage> = {}): SoldPackage => ({
    line_no: 1,
    item_id: 'care',
    name: 'Shoe Care',
    icon: null,
    colour: null,
    quantity: 2,
    queue_id: null,
    photos: [],
    ...more,
});
const inCare = (more: Partial<SoldItem> = {}) =>
    cleaning({ part: 1, package: care(), ...more });
const singles = (item: SoldItem) => boughtTogether([item])[0].items[0].singles;
const until = (...items: SoldItem[]) =>
    photosUntil({ items, released: null, void: null });
const UNTIL_START =
    'Up to 5 photos each. They can be changed until you press Start.';

describe('a single item with add-ons', () => {
    it('f024 AS2-10 asks for a photo as the strictest of its own', () => {
        const asks = (own: SoldItem['asks_photo']) =>
            singles(
                cleaning({
                    asks_photo: own,
                    open_pieces: [1, 2],
                    add_ons: [
                        addOn(2, { asks_photo: 'optional' }),
                        addOn(2, { asks_photo: 'required' }),
                    ],
                }),
            ).map((s) => s.asks);
        expect(asks('no')).toEqual(['no', 'required']);
        expect(asks('optional')).toEqual(['optional', 'required']);
        expect(asks('required')).toEqual(['required', 'required']);
    });

    it('f024 AS2-10 takes no photo when only the other one asks', () => {
        const [first, second] = singles(
            cleaning({
                open_pieces: [1, 2],
                add_ons: [addOn(2, { asks_photo: 'required' })],
            }),
        );
        expect([first.open, second.open]).toEqual([false, true]);
    });

    it('f024 AS2-10 says why the photo of its add-on is missing', () => {
        const add_ons = [
            addOn(1),
            addOn(2, { asks_photo: 'required', no_photo: 'camera' }),
        ];
        expect(singles(cleaning({ add_ons })).map((s) => s.no_photo)).toEqual([
            null,
            'camera',
        ]);
    });

    it('f024 AS2-10 is not changed by what was taken with its package', () => {
        const item = inCare({
            asks_photo: 'optional',
            open_pieces: [1, 2],
            add_ons: [addOn(1, { asks_photo: 'required', no_photo: 'space' })],
        });
        expect(singles(item)).toMatchObject([
            { asks: 'optional', no_photo: null, open: true },
            { asks: 'optional', no_photo: null, open: true },
        ]);
    });
});

describe('until when the photos can change', () => {
    it('f024 AS2-10 is said when only an add-on asks, and only it is followed', () => {
        const asking = addOn(2, {
            asks_photo: 'required',
            queue_id: 'services',
        });
        const item = cleaning({ open_pieces: [1, 2], add_ons: [asking] });
        expect(until(item)).toEqual([UNTIL_START]);
        expect(until({ ...item, open_pieces: [] })).toEqual([
            'Started. The photos can no longer be changed.',
        ]);
        expect(
            until({ ...item, add_ons: [{ ...asking, queue_id: null }] }),
        ).toEqual([]);
        expect(
            until({ ...item, add_ons: [{ ...asking, asks_photo: 'no' }] }),
        ).toEqual([]);
    });

    it('f024 AS2-10 is not said for the photos of a package itself', () => {
        const asking = addOn(1, {
            asks_photo: 'required',
            queue_id: 'services',
        });
        expect(until(inCare({ add_ons: [asking] }))).toEqual([]);
    });
});

describe('what the queue follows', () => {
    /** An order of these, with this many single items of the last line followed. */
    const followed = (items: SoldItem[], things: Thing[]) =>
        ({
            items,
            runs: [],
            laundry: null,
            queues: [
                partOf(
                    SERVICES,
                    things.map((t) => thingNow('services-0', t)),
                ),
            ],
            releases: [],
            released: null,
        }) as unknown as OrderRow;
    const here = (order: OrderRow) => shownOf(order, SERVICES.id, [SERVICES]);
    const text = (order: OrderRow) =>
        rowNames({
            order,
            part: SERVICES.id,
            queues: [SERVICES],
            here: here(order),
        });
    const each = (more: Omit<Thing & { line: number }, 'piece'>): Thing[] => [
        { ...more, piece: 1 },
        { ...more, piece: 2 },
    ];

    it('f024 AS2-10 has an item of which an add-on is followed', () => {
        expect(text(followed([cleaning()], [{ line: 1, piece: 2 }]))).toBe(
            'Deep Cleaning',
        );
        expect(text(followed([cleaning()], each({ line: 1 })))).toBe(
            '2 × Deep Cleaning',
        );
    });

    it('f024 AS2-10 has the package, not its first item, for an add-on of its own', () => {
        const polish = bought('service', 'Polish', {
            part: 2,
            package: care(),
        });

        expect(text(followed([inCare()], each({ line: 1 })))).toBe(
            '2 × Shoe Care',
        );
        expect(
            text(
                followed(
                    [inCare(), polish],
                    [...each({ line: 1 }), { line: 1, part: 2, piece: 1 }],
                ),
            ),
        ).toBe('2 × Shoe Care, Polish');
    });

    it('f024 AS2-10 shows the photos that their add-ons asked for', () => {
        const of = (item: SoldItem) =>
            photosOf(here(followed([item], each({ line: 1 })))).map(
                ({ id }) => id,
            );
        expect(of(cleaning({ photos: [photo('a', 2)] }))).toEqual(['a']);
        expect(
            of(inCare({ package: care({ photos: [photo('b', 2)] }) })),
        ).toEqual(['b']);
    });
});
