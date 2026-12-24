import { useEffect } from 'react';
import { refresh } from '@/lib/refresh';

const EVERY_MS = 30_000;

/**
 * Asks for the frame's shift, money and machine names again every 30 seconds; the machines'
 * states come by the live stream. Behind another window it waits, and catches up on return.
 */
export function useFrameRefresh(active: boolean): void {
    useEffect(() => {
        if (!active) {
            return;
        }

        let missed = false;
        const ask = () => {
            missed = document.visibilityState === 'hidden';

            if (!missed) {
                refresh(['frame']);
            }
        };
        const onVisible = () => {
            if (missed && document.visibilityState !== 'hidden') {
                ask();
            }
        };
        const timer = setInterval(ask, EVERY_MS);
        document.addEventListener('visibilitychange', onVisible);

        return () => {
            clearInterval(timer);
            document.removeEventListener('visibilitychange', onVisible);
        };
    }, [active]);
}
