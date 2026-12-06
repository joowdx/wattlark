import { useEffect, useState } from 'react';
import type { Gap } from '@/components/PowerChart';
import type { Row } from '@/components/ReadingsTable';
import type { WindowLinks } from '@/components/ReadingsWindowBar';
import type { LiveReading } from '@/hooks/useLiveShop';
import type { Cycle } from '@/types';

export type ReadingWindow = {
    from_ms: number;
    to_ms: number;
    live: boolean;
    now_ms: number;
};
export type Series = {
    from_ms: number;
    to_ms: number;
    bucket_ms: number;
    points: [number, number][];
    gaps: Gap[];
};
export type Totals = {
    energy_wh: number;
    peak_w: number | null;
    count: number;
};

/** What the page shows: one window and everything drawn over it. */
export type View = {
    window: ReadingWindow;
    links: WindowLinks;
    series: Series;
    totals: Totals;
    latest: Row[];
    cycles: Cycle[];
};

/** Rows the server sends in `latest`. */
const LIST_ROWS = 20;

/**
 * The shown view. A response that refused the window keeps it; only an accepted one replaces it
 * (research R2). While live, a reading newer than any shown joins the chart and list (R6).
 */
export function useReadingsView(
    incomingView: View,
    refused: boolean,
    incoming: LiveReading | undefined,
    thresholdMs: number,
) {
    const [view, setView] = useState(incomingView);
    const [adopted, setAdopted] = useState(incomingView.series);

    if (adopted !== incomingView.series && !refused) {
        setAdopted(incomingView.series);
        setView(incomingView);
    }

    useEffect(() => {
        if (!incoming || !view.window.live) {
            return;
        }

        const row: Row = {
            ts_ms: incoming.ts_ms,
            power_w: incoming.power_w,
            voltage_v: incoming.voltage_v ?? null,
            current_a: incoming.current_a ?? null,
            relay_on: incoming.relay_on ?? true,
        };
        // eslint-disable-next-line react-hooks/set-state-in-effect
        setView((v) => {
            const last = v.series.points.at(-1);

            if (last && last[0] >= row.ts_ms) {
                return v;
            }

            const gap: Gap[] =
                last && row.ts_ms - last[0] > thresholdMs
                    ? [[last[0], row.ts_ms]]
                    : [];

            return {
                ...v,
                series: {
                    ...v.series,
                    points: [...v.series.points, [row.ts_ms, row.power_w]],
                    gaps: [...v.series.gaps, ...gap],
                },
                latest: [row, ...v.latest].slice(0, LIST_ROWS),
            };
        });
        // Only a new reading matters, not a new object for the same one.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [incoming?.ts_ms]);

    return view;
}
