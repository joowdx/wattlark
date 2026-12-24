import type { OpenShift } from '@/types';

/** Which shift the owner's money goes into, and with two open that it is the first one (013 AS6-3). */
export function intoShift(shift: OpenShift | null): string {
    if (!shift) {
        return 'No shift open. It goes under your name.';
    }

    const { attendant, others } = shift;

    if (others.length === 0) {
        return `Goes into ${attendant}'s open shift.`;
    }

    const also = others.map((o) => `${o}'s`).join(', ');

    return `Goes into ${attendant}'s open shift, the first opened. Also open: ${also}.`;
}
