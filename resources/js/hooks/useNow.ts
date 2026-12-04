import { useEffect, useState } from 'react';

/**
 * The server's current time in UTC milliseconds, moving on every `intervalMs` (research R21). The
 * browser's clock may be off: `serverNowMs` (a page prop) gives the offset when the page mounts.
 * The offset is the clock difference, so later visits with a new `serverNowMs` keep it.
 */
export function useNow(serverNowMs: number, intervalMs = 1000): number {
    const [offset] = useState(() => serverNowMs - Date.now());
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        const id = setInterval(() => setNow(Date.now()), intervalMs);

        return () => clearInterval(id);
    }, [intervalMs]);

    return now + offset;
}
