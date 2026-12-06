import { useEffect, useRef, useState } from 'react';
import { STRIP_SECONDS } from '@/components/MachineCard';

/**
 * The 60-second strip of each device (on its machine card), kept in the browser: once a
 * second it takes each device's live watts, or `null` when there is no live reading, and keeps
 * the last 60. It starts from the minute the server stored, so the strip is full on open.
 */
export function useStrip(
    ids: readonly string[],
    watts: (id: string) => number | null,
    stored: (id: string) => readonly (number | null)[],
): (id: string) => readonly (number | null)[] {
    const [strips, setStrips] = useState<
        Readonly<Record<string, readonly (number | null)[]>>
    >(() => Object.fromEntries(ids.map((id) => [id, stored(id)])));
    // The sampler reads the latest values without restarting its timer.
    const latest = useRef({ ids, watts });

    useEffect(() => {
        latest.current = { ids, watts };
    });

    useEffect(() => {
        const sample = () =>
            setStrips((prev) => {
                const { ids: now, watts: w } = latest.current;
                const next: Record<string, readonly (number | null)[]> = {};

                for (const id of now) {
                    next[id] = [...(prev[id] ?? []), w(id)].slice(
                        -STRIP_SECONDS,
                    );
                }

                return next;
            });
        const timer = setInterval(sample, 1000);

        return () => clearInterval(timer);
    }, []);

    return (id) => strips[id] ?? [];
}
