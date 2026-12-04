import { useEffect, useRef, useState } from 'react';
import { STRIP_SECONDS } from '@/components/MachineCard';

/**
 * The 60-second strip of each device (DESIGN.md "Machine Row"), kept in the browser: once a
 * second it takes each device's live watts, or `null` when there is no live reading, and keeps
 * the last 60. The page has no history when it opens, so the strip fills from the right.
 */
export function useStrip(
    ids: readonly number[],
    watts: (id: number) => number | null,
): (id: number) => readonly (number | null)[] {
    const [strips, setStrips] = useState<
        Readonly<Record<number, readonly (number | null)[]>>
    >({});
    // The sampler reads the latest values without restarting its timer.
    const latest = useRef({ ids, watts });

    useEffect(() => {
        latest.current = { ids, watts };
    });

    useEffect(() => {
        const sample = () =>
            setStrips((prev) => {
                const { ids: now, watts: w } = latest.current;
                const next: Record<number, readonly (number | null)[]> = {};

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
