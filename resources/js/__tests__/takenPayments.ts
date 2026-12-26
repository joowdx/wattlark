import type { Money, TakenPayment } from '@/types';

export const peso = (minor: number): Money => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});

/** 10:32 AM in Manila on a Sunday. */
export const PAID = Date.UTC(2026, 11, 27, 2, 32);

/** A payment with GCash that has nothing to say. */
export const taken = (more: Partial<TakenPayment> = {}): TakenPayment => ({
    id: 'p1',
    sale_id: 'sale1',
    later: true,
    ts_ms: PAID,
    arrived_ms: PAID,
    time_certain: true,
    name: 'Order 17, Nilo',
    sold: '1 × Standard Wash',
    method: { id: 'm-gcash', name: 'GCash' },
    account: { number: '0917 555 0142' },
    amount: peso(14_000),
    reference: '204615',
    ref_source: 'read',
    ref_read: null,
    photo: 'none',
    photo_url: null,
    receipt: null,
    doubts: [],
    state: 'counted',
    old_details: false,
    deleted_method: false,
    by: 'jun',
    device: null,
    by_owner: false,
    taken_by_other: false,
    undos: [],
    can_undo: false,
    received: null,
    ...more,
});
