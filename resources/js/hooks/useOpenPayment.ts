import { useState } from 'react';
import type { TakenPayment } from '@/types';

/**
 * Which payment of a list is open. It keeps the order that the list had when it was opened; a step
 * past the last row waits there until older ones are loaded (026 research R11).
 */
export function useOpenPayment(rows: TakenPayment[], fetchNext: () => void) {
    const [opened, setOpened] = useState<{
        list: TakenPayment[];
        at: number;
    } | null>(null);

    const list = opened ? withOlder(opened.list, rows) : [];
    const at = Math.min(opened?.at ?? 0, list.length - 1);

    return {
        /** None is open when there is none. */
        payment: list[at] as TakenPayment | undefined,
        at,
        loaded: list.length,
        open: (payment: TakenPayment) =>
            setOpened({ list: rows, at: rows.indexOf(payment) }),
        step: (by: number) => {
            const to = Math.max(at + by, 0);

            if (to >= list.length) {
                fetchNext();
            }

            setOpened({ list, at: to });
        },
        close: () => setOpened(null),
    };
}

/** `list` with the rows that were added below it since. */
function withOlder(list: TakenPayment[], rows: TakenPayment[]) {
    const last = rows.findIndex((row) => row.id === list.at(-1)?.id);

    return last < 0 ? list : [...list, ...rows.slice(last + 1)];
}
