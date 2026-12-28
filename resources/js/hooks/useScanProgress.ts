import { useEffect, useState } from 'react';
import { meterScans } from '@/lib/routes';

/** How far the search for meters is (022 AS2-18). */
export type ScanProgress = {
    /** The network that is searched now, as "172.27.50.x". */
    network: string | null;
    done: number;
    of: number;
};

const EVERY_MS = 500;

/** Asks how far the scan of the shop is for as long as this is on the page. */
export function useScanProgress(shopId: string): ScanProgress | null {
    const [progress, setProgress] = useState<ScanProgress | null>(null);

    useEffect(() => {
        const stop = new AbortController();
        const ask = async () => {
            try {
                const answer = await fetch(meterScans.show.url(shopId), {
                    headers: { Accept: 'application/json' },
                    signal: stop.signal,
                });

                if (answer.ok) {
                    setProgress((await answer.json()) as ScanProgress | null);
                }
            } catch {
                // The scan itself says when the server is gone.
            }

            if (!stop.signal.aborted) {
                timer = window.setTimeout(ask, EVERY_MS);
            }
        };
        let timer = window.setTimeout(ask, EVERY_MS);

        return () => {
            stop.abort();
            window.clearTimeout(timer);
        };
    }, [shopId]);

    return progress;
}
