import { router } from '@inertiajs/react';
import { useState } from 'react';
import type { FormErrors } from '@/components/FormError';
import { useSubmitKey } from '@/hooks/useSubmitKey';
import { orderSteps } from '@/lib/routes';
import type { StepSent } from '@/types';

type Told = {
    onStart?: () => void;
    onFinish?: () => void;
    onMarked?: () => void;
    onRefused?: (errors: FormErrors, steps: StepSent[]) => void;
};

/** Marks steps on an order. */
export function useMarkStep(orderId: string, told: Told = {}) {
    const [errors, setErrors] = useState<FormErrors>({});
    const [unreached, setUnreached] = useState(false);
    const [sending, setSending] = useState(false);
    const keyOf = useSubmitKey();

    function mark(steps: StepSent[], after: string | null) {
        const notReached = () => {
            setUnreached(true);

            return false;
        };

        router.post(
            orderSteps.store.url(orderId),
            { submit_key: keyOf([orderId, after, steps]), after, steps },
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
                    told.onRefused?.(refused, steps);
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
