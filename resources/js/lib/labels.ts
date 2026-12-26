import { usePage } from '@inertiajs/react';
import type {
    CodeAccount,
    ItemKind,
    Labels,
    MethodCode,
    NoPhoto,
    SaleState,
    ServicePhotoState,
    TakenPayment,
    WriteOffReason,
} from '@/types';

// Plain words for the codes the screens show (005 FR-011). The texts live in
// src/http/resources/labels.rs and arrive once as the `labels` shared prop.

/** The label table of the current page. */
export function useLabels(): Labels {
    return usePage().props.labels;
}

/** A gap cause code; an unknown code still reads as words. */
export function causeText(labels: Labels, code: string): string {
    return labels.causes[code] ?? `Other cause (${code})`;
}

/** An event kind code; an unknown code still reads as words. */
export function kindText(labels: Labels, code: string): string {
    return labels.kinds[code] ?? `Other event (${code})`;
}

/** A device or machine state from the status page or the live stream. */
export function stateText(labels: Labels, code: string): string {
    return labels.states[code] ?? 'Unknown state';
}

/** The causes that are not the meter's own, so its gap reads No reading (009 FR-007). */
const SERVER_SIDE = ['server_offline', 'router_unreachable'];

/** A meter's own state, as the server words it on Meters. */
export function meterStateText(
    labels: Labels,
    meter: { state: string; gap_cause: string | null },
): string {
    return meter.state === 'gap' && SERVER_SIDE.includes(meter.gap_cause ?? '')
        ? statusText(labels, 'no_reading')
        : stateText(labels, meter.state);
}

/** A machine's one status (spec 009). */
export function statusText(labels: Labels, code: string): string {
    return labels.statuses?.[code] ?? 'Unknown status';
}

/** A cycle status, incomplete reason or flag (spec 002 FR-016). */
export function cycleText(labels: Labels, code: string): string {
    return labels.cycles?.[code] ?? `Other (${code})`;
}

/** What became of a photo taken for a service; `withChange` for one that came after the sale (021). */
export const servicePhotoText = (
    labels: Labels,
    state: ServicePhotoState,
    withChange = false,
) =>
    state === 'here' && withChange
        ? 'The photo taken for this change'
        : labels.photos[state];

/** "1 meter", "6 meters". */
export const counted = (count: number, one: string, many = `${one}s`) =>
    `${count} ${count === 1 ? one : many}`;

export const cyclesTodayText = (count: number) =>
    `${counted(count, 'cycle')} today`;

/** The flag codes a cycle carries, in reading order. */
export function cycleFlags(cycle: {
    spans_gap: boolean;
    boundary_uncertain: boolean;
    profile_not_validated: boolean;
}): string[] {
    return (
        ['spans_gap', 'boundary_uncertain', 'profile_not_validated'] as const
    ).filter((flag) => cycle[flag]);
}

/** What a price-list item is sold for (spec 003). */
export const ITEM_KINDS: Record<ItemKind, string> = {
    package: 'Package',
    washer: 'Washing',
    dryer: 'Drying',
    service: 'Service',
    product: 'Product',
};

/** How a sale was paid: the name of its method, or cash. */
export const paidBy = (method: string | null | undefined) => method ?? 'Cash';

/** What a payment code is marked as (015 FR-038). */
export const CODE_KINDS: Record<CodeAccount['kind'], string> = {
    personal: 'Personal',
    business: 'Business',
};

/** A bank's name, or the code it goes by when the server has no name for it. */
export const bankText = (bank: CodeAccount['bank']) =>
    bank.name ?? `Bank code ${bank.id}`;

/** The account a method pays into, on one line. */
export const accountText = (code: MethodCode) =>
    [
        CODE_KINDS[code.kind],
        bankText(code.bank),
        code.account_name ?? code.full_name,
        `ends in ${code.account_end}`,
    ].join(' · ');

export const SALE_STATES: Record<SaleState, string> = {
    recorded: 'Recorded',
    void_pending: 'Void requested',
    voided: 'Voided',
    void_rejected: 'Void rejected',
};

/** Why a payment does not count; nothing for one that does. */
export const PAYMENT_OFF: Partial<Record<TakenPayment['state'], string>> = {
    undone: 'Undone',
    voided: 'Sale voided',
    double: 'Second payment, not counted',
};

export const WRITE_OFF_REASONS: Record<WriteOffReason, string> = {
    damaged: 'Damaged',
    expired: 'Expired',
    shop_use: 'Shop use',
    other: 'Other',
};

/** Why a sold item has no photo although one was required (021). */
export const NO_PHOTO: Record<NoPhoto, string> = {
    camera: 'No photo: camera did not work',
    space: 'No photo: tablet was full',
    skipped: 'No photo: skipped',
};

/** The owner's answer to a void request. */
export const VOID_OUTCOMES: Record<'approve' | 'reject', string> = {
    approve: 'Approved',
    reject: 'Rejected',
};

/** Who did it, and on which shop phone when it came from the app (010 AS7-7). */
export function withDevice(name: string, device?: string | null): string {
    return device ? `${name} · ${device}` : name;
}
