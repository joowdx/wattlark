import { router, usePage, useRemember } from '@inertiajs/react';
import { useRef, useState } from 'react';
import { receivedPayments } from '@/lib/routes';
import type { SharedProps, TakenPayment } from '@/types';

/** All that the server is asked for again after a change, so the rows stay where they are. */
export const AFTER_CHANGE = ['totals', 'paymentsToCheck'];

const pageAddress = () => location.pathname + location.search;

type Change = Partial<Pick<TakenPayment, 'received' | 'state' | 'can_undo'>>;

export type PaymentChanges = {
    /** A payment as it is after what the owner did here. */
    now: (payment: TakenPayment) => TakenPayment;
    tick: (payment: TakenPayment, on: boolean) => void;
    /** The payment whose tick was not saved. */
    failed: string | null;
    undone: (payment: TakenPayment) => void;
};

/**
 * What the owner did to payments that are on the page (026 research R10), kept with the page in the
 * browser's history. A tick is drawn at once and taken back when it is not saved.
 */
export function usePaymentChanges(key: string): PaymentChanges {
    const { owner } = usePage<SharedProps>().props;
    const [changes, setChanges] = useRemember<Record<string, Change>>({}, key);
    const [failed, setFailed] = useState<string | null>(null);
    const saving = useRef(new Set<string>());
    const change = (id: string, more: Change) =>
        setChanges((all) => ({ ...all, [id]: { ...all[id], ...more } }));

    return {
        now: (payment) => ({ ...payment, ...changes[payment.id] }),
        failed,
        undone: ({ id }) => change(id, { state: 'undone', can_undo: false }),
        tick: ({ id, received }, on) => {
            // Two answers could come in the other order.
            if (saving.current.has(id)) {
                return;
            }

            const takeBack = () => {
                change(id, { received });
                setFailed(id);

                // The page says it, so Inertia need not.
                return false;
            };

            const address = pageAddress();
            let late = false;

            saving.current.add(id);
            setFailed(null);
            change(id, {
                received: on
                    ? { by: owner?.username ?? '', ts_ms: Date.now() }
                    : null,
            });
            router.put(
                receivedPayments.update.url(id),
                { received: on },
                {
                    // Ticks one after the other do not stop each other.
                    async: true,
                    only: AFTER_CHANGE,
                    preserveScroll: true,
                    preserveState: true,
                    // Another filter was picked meanwhile: these are not its totals.
                    onBeforeUpdate: (page) => {
                        late = pageAddress() !== address;

                        if (late) {
                            page.url = pageAddress();
                        }
                    },
                    onSuccess: () => {
                        if (late) {
                            router.reload({ only: AFTER_CHANGE });
                        }
                    },
                    onError: takeBack,
                    onHttpException: takeBack,
                    onNetworkError: takeBack,
                    onFinish: () => saving.current.delete(id),
                },
            );
        },
    };
}
