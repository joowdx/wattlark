import type { OpenShift } from '@/types';

/** Which shift the owner's money goes into. */
export function intoShift(shift: OpenShift | null): string {
    if (!shift) {
        return 'No shift open. It goes under your name.';
    }

    return `Goes into ${shift.attendant}'s open shift.`;
}

/** With more than one shift open, that `intoShift` names the first of them (013 AS6-3). */
export function otherShifts(shift: OpenShift | null): string | null {
    if (!shift || shift.others.length === 0) {
        return null;
    }

    const others = shift.others.map((o) => `${o}'s`).join(', ');

    return `The first opened. Also open: ${others}.`;
}
