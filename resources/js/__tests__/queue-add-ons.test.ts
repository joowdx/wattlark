import { describe, expect, it } from 'vitest';
import {
    boughtTogether,
    photosUntil,
    servicePhotosOf,
    servicesText,
} from '@/lib/queue';
import type {
    OrderRow,
    ServicePhoto,
    SoldAddOn,
    SoldItem,
    SoldPackage,
} from '@/types';
import { bought } from './queueRows';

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
                    photos_open: true,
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
                photos_open: true,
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
            photos_open: true,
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
        const asking = addOn(2, { asks_photo: 'required', tracked: true });
        const item = cleaning({ photos_open: true, add_ons: [asking] });
        expect(until(item)).toEqual([UNTIL_START]);
        expect(until({ ...item, photos_open: false })).toEqual([
            'Started. The photos can no longer be changed.',
        ]);
        expect(
            until({ ...item, add_ons: [{ ...asking, tracked: false }] }),
        ).toEqual([]);
        expect(
            until({ ...item, add_ons: [{ ...asking, asks_photo: 'no' }] }),
        ).toEqual([]);
    });

    it('f024 AS2-10 is not said for the photos of a package itself', () => {
        const asking = addOn(1, { asks_photo: 'required', tracked: true });
        expect(until(inCare({ add_ons: [asking] }))).toEqual([]);
    });
});

describe('the services that the queue follows', () => {
    const text = (...items: SoldItem[]) => servicesText({ items });
    const tracked = [addOn(2, { tracked: true })];

    it('f024 AS2-10 have an item of which an add-on is tracked', () => {
        expect(text(cleaning({ add_ons: tracked }))).toBe('2 × Deep Cleaning');
        expect(text(cleaning({ add_ons: [addOn(1)] }))).toBe('');
    });

    it('f024 AS2-10 have the package, not its first item, for an add-on of its own', () => {
        const first = inCare({ add_ons: tracked });
        const polish = bought('service', 'Polish', {
            part: 2,
            package: care(),
            tracked: true,
        });
        expect(text(first)).toBe('2 × Shoe Care');
        expect(text(first, polish)).toBe('2 × Shoe Care, Polish');
    });

    it('f024 AS2-10 show the photos that their add-ons asked for', () => {
        const of = (item: SoldItem) =>
            servicePhotosOf({ items: [item] } as OrderRow).map(({ id }) => id);
        expect(
            of(cleaning({ add_ons: tracked, photos: [photo('a', 2)] })),
        ).toEqual(['a']);
        expect(
            of(
                inCare({
                    add_ons: tracked,
                    package: care({ photos: [photo('b', 2)] }),
                }),
            ),
        ).toEqual(['b']);
    });
});
