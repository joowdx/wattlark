import { router } from '@inertiajs/react';
import { useRef, useState } from 'react';
import type { FormErrors } from '@/components/FormError';
import { orderSteps } from '@/lib/routes';
import { newKey } from '@/lib/submitKey';
import type { StepSent } from '@/types';

type Told = {
    onStart?: () => void;
    onFinish?: () => void;
    onMarked?: () => void;
    onRefused?: (errors: FormErrors) => void;
};

/**
 * Marks steps on an order. The same steps sent again after the server was not reached go by the
 * same key, so they are saved once.
 */
export function useMarkStep(orderId: string, told: Told = {}) {
    const [errors, setErrors] = useState<FormErrors>({});
    const [unreached, setUnreached] = useState(false);
    const [sending, setSending] = useState(false);
    const tried = useRef<{ what: string; key: string }>(null);

    function mark(steps: StepSent[], after: string | null) {
        const what = JSON.stringify([orderId, after, steps]);

        if (tried.current?.what !== what) {
            tried.current = { what, key: newKey() };
        }

        const notReached = () => {
            setUnreached(true);

            return false;
        };

        router.post(
            orderSteps.store.url(orderId),
            { submit_key: tried.current.key, after, steps },
            {
                preserveScroll: true,
                onStart: () => {
                    setErrors({});
                    setUnreached(false);
                    setSending(true);
                    told.onStart?.();
                },
                onSuccess: () => told.onMarked?.(),
                onError: (refused) => {
                    setErrors(refused);
                    told.onRefused?.(refused);
                },
                onNetworkError: notReached,
                onHttpException: ({ status }) =>
                    status >= 500 ? notReached() : undefined,
                onFinish: () => {
                    setSending(false);
                    told.onFinish?.();
                },
            },
        );
    }

    return { mark, errors, unreached, sending };
}
