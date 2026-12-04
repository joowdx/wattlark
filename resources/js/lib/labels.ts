import { usePage } from '@inertiajs/react';
import type { Labels } from '@/types';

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
