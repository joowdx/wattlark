import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { FormErrors } from '@/components/FormError';
import { meterScans } from '@/lib/routes';
import type { Flash, FoundMeter } from '@/types';

export type MeterScan = {
    /** Undefined until a scan of the network, or an address, has told something. */
    found?: FoundMeter[];
    looking: 'network' | 'address' | null;
    errors: FormErrors;
    /** Why there is no result, when the server did not refuse. */
    trouble?: string;
    /** The address that was looked at last had no meter that can be read. */
    unreadable: boolean;
    /** The meter that an address led to last. */
    at?: { mac: string };
    /** Looks on the whole network, or at one address of it. */
    look: (ip?: string) => void;
    /** What was told of the last look is over. */
    forget: () => void;
};

/** Looks for meters: on the network at once, and then as it is asked. */
export function useMeterScan(shopId: string): MeterScan {
    const [found, setFound] = useState<FoundMeter[]>();
    const [state, setState] = useState<
        Omit<MeterScan, 'found' | 'looking' | 'look' | 'forget'>
    >({ errors: {}, unreadable: false });
    const [looking, setLooking] = useState<MeterScan['looking']>('network');
    const started = useRef(false);
    const cancel = useRef<() => void>(undefined);

    const told = (more: Partial<typeof state>) =>
        setState({ errors: {}, unreadable: false, ...more });
    const unreached = () => {
        told({ trouble: 'The server could not be reached.' });

        // The form says it, so Inertia need not.
        return false;
    };

    const look = (ip?: string) =>
        router.post(
            meterScans.store.url(shopId),
            ip === undefined ? {} : { ip },
            {
                preserveScroll: true,
                preserveState: true,
                onCancelToken: (token) => {
                    cancel.current = token.cancel;
                },
                onStart: () => {
                    setLooking(ip === undefined ? 'network' : 'address');
                    told({});
                },
                onSuccess: ({ flash }) => {
                    // It is shown once, and another request may have been the one to get it.
                    const { scan } = flash as Flash;

                    if (!scan) {
                        told({ trouble: 'The result was lost. Scan again.' });
                    } else if (ip === undefined) {
                        setFound(scan.found);
                    } else {
                        const macs = scan.found.map((f) => f.mac);
                        setFound((before = []) => [
                            ...scan.found,
                            ...before.filter((f) => !macs.includes(f.mac)),
                        ]);
                        told({
                            at: macs.length > 0 ? { mac: macs[0] } : undefined,
                            unreadable: scan.found.some(
                                (f) => f.support === 'not_yet',
                            ),
                        });
                    }
                },
                onError: (errors) =>
                    told({
                        errors,
                        unreadable: errors._code === 'not_a_meter',
                    }),
                onNetworkError: unreached,
                onHttpException: ({ status }) =>
                    status >= 500 ? unreached() : undefined,
                onFinish: () => {
                    cancel.current = undefined;
                    setLooking(null);
                },
            },
        );

    useEffect(() => {
        if (!started.current) {
            started.current = true;
            look();
        }

        return () => {
            // The server looks for one form at a time: this one is closed.
            started.current = false;
            cancel.current?.();
        };
        // Only when it opens.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    return { found, looking, look, forget: () => told({}), ...state };
}
