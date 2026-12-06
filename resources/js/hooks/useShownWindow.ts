import { router, usePoll } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { ReadingWindow } from '@/hooks/useReadingsView';
import { panBy, zoomAt } from '@/lib/chartWindow';
import type { Gesture, Limits, Shown } from '@/lib/chartWindow';
import { fmtInZone, localDateTime } from '@/lib/time';

/** The window's props, reloaded once a gesture settles; the cycle history stays as it is. */
export const WINDOW_PROPS = [
    'window',
    'links',
    'series',
    'totals',
    'latest',
    'cycles_in_window',
    'fields',
];
/** How long after the last gesture step the page asks for the settled window. */
const SETTLE_MS = 250;
/** How often a window ending at now asks again for its totals, cycles and points (research R6). */
const POLL_MS = 5000;

/**
 * The window the chart shows: the server's, or one a gesture moved to. Gestures redraw at once
 * from the loaded points; 250 ms after the last one the page asks for that window, replacing
 * the address, and says what it now shows (008 research R4, R5). A window ending at now polls
 * for its props while no gesture is under way; one ending before now stays put.
 */
export function useShownWindow(
    server: ReadingWindow,
    limits: Limits,
    now: number,
    path: string,
    tz: string,
) {
    const [moved, setMoved] = useState<Shown | null>(null);
    const [said, setSaid] = useState('');
    const shownOf = (m: Shown | null) => {
        const b = m ?? server;
        const to_ms = b.live ? now : b.to_ms;

        return { from_ms: to_ms - (b.to_ms - b.from_ms), to_ms };
    };
    const { from_ms: fromMs, to_ms: toMs } = shownOf(moved);
    const following = server.live && moved === null;
    const { start, stop } = usePoll(
        POLL_MS,
        { only: WINDOW_PROPS },
        { autoStart: false },
    );

    useEffect(() => {
        if (!following) {
            return;
        }

        start();

        return stop;
    }, [following, start, stop]);

    const onGesture = (g: Gesture) =>
        setMoved((m) => {
            const shown = shownOf(m);

            return g.kind === 'zoom'
                ? zoomAt(shown, g.anchor, g.factor, limits, now)
                : panBy(shown, g.fraction, limits, now);
        });

    useEffect(() => {
        if (!moved) {
            return;
        }

        const timer = setTimeout(() => {
            const len = moved.to_ms - moved.from_ms;
            const query = moved.live
                ? { last: Math.round(len / 1000) }
                : {
                      from: localDateTime(moved.from_ms, tz),
                      to: localDateTime(moved.to_ms, tz),
                  };
            router.get(path, query, {
                only: WINDOW_PROPS,
                preserveState: true,
                preserveScroll: true,
                replace: true,
                onSuccess: () => {
                    setMoved((m) => (m === moved ? null : m));
                    setSaid(
                        moved.live
                            ? `Showing the last ${Math.round(len / 60_000)} minutes`
                            : `Showing ${fmtInZone(moved.from_ms, tz)} to ${fmtInZone(moved.to_ms, tz)}`,
                    );
                },
            });
        }, SETTLE_MS);

        return () => clearTimeout(timer);
    }, [moved, path, tz]);

    return { fromMs, toMs, onGesture, said };
}
