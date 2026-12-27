import type { OrderRow, SoldItem } from '@/types';

/** What the server says of a file for a photo. */
export const PHOTO_LIMIT = {
    bytes: 1_000,
    message: 'That photo is too large.',
};

/** Something sold with an order, that the queue does not follow by itself. */
export const bought = (
    kind: SoldItem['kind'],
    name: string,
    more: Partial<SoldItem> = {},
): SoldItem => ({
    line: 1,
    part: null,
    item_id: name,
    kind,
    name,
    quantity: 1,
    package: null,
    tracked: false,
    asks_photo: 'no',
    photos_open: false,
    icon: null,
    colour: null,
    photos: [],
    no_photo: null,
    add_ons: [],
    ...more,
});

/** An order of washes and dries alone, whose laundry is where the whole order is. */
export type LaundryRow = Omit<OrderRow, 'laundry' | 'services'> & {
    undoes_next: string | null;
};

export const laundryOnly = ({ undoes_next, ...row }: LaundryRow): OrderRow => ({
    ...row,
    laundry: { stage: row.stage, since_ms: row.since_ms, undoes_next },
    services: null,
});
