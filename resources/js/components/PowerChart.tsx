import { useId, useMemo, useRef, useState } from 'react';
import type { PointerEvent } from 'react';
import { useChartGestures } from '@/hooks/useChartGestures';
import type { Gesture } from '@/lib/chartWindow';
import { timeOfDay } from '@/lib/time';

export type PowerPoint = { ts_ms: number; power_w: number };

/** A shaded stretch behind the line, e.g. a cycle; an open one runs to the chart's end. */
export type ChartBand = {
    from_ms: number;
    to_ms: number | null;
    label: string;
};

/** The bands clipped to `[fromMs, toMs]`, as x and width in chart units; outside ones dropped. */
export function bandBoxes(
    bands: readonly ChartBand[],
    fromMs: number,
    toMs: number,
    width: number,
) {
    const span = Math.max(1, toMs - fromMs);

    return bands.flatMap((b) => {
        const a = Math.max(b.from_ms, fromMs);
        const z = Math.min(b.to_ms ?? toMs, toMs);

        if (z <= a) {
            return [];
        }

        return [
            {
                x: ((a - fromMs) / span) * width,
                w: ((z - a) / span) * width,
                label: b.label,
            },
        ];
    });
}

/** Watts with a thousands separator: `1,903 W`. */
export function wattsText(w: number): string {
    return `${Math.round(w).toLocaleString('en-US')} W`;
}

/** The top of the scale: four even steps that clear the peak. */
export function scaleTop(peak: number): number {
    const quarter = Math.max(peak, 1) / 4;
    const step =
        [5, 10, 25, 50, 100, 250, 500].find((s) => s >= quarter) ??
        Math.ceil(quarter / 500) * 500;

    return step * 4;
}

/** A silence the server saw: the readings either side, further apart than the threshold. */
export type Gap = readonly [number, number];

/** Runs of points split at each gap; a gap hidden inside a pair of points splits that pair. */
export function runs(points: readonly PowerPoint[], gaps: readonly Gap[]) {
    const out: PowerPoint[][] = [];
    let g = 0;

    for (const p of points) {
        const run = out.at(-1);
        const last = run?.at(-1);

        while (g < gaps.length && last && gaps[g][1] <= last.ts_ms) {
            g++;
        }

        const broken =
            g < gaps.length &&
            last &&
            gaps[g][0] >= last.ts_ms &&
            gaps[g][1] <= p.ts_ms;

        if (run && last && !broken) {
            run.push(p);
        } else {
            out.push([p]);
        }
    }

    return out;
}

const W = 1000;
const H = 300;
const TICKS = 4;

/**
 * Power over `[fromMs, toMs]` as a line; the points may run past either edge, which hides them.
 * Each gap the server saw breaks the line, so a missed stretch shows as missing. Pointing at the
 * chart reads out the nearest point.
 */
export default function PowerChart({
    points,
    fromMs,
    toMs,
    gaps,
    tz,
    label,
    colour,
    bands = [],
    onGesture = () => {},
}: {
    points: readonly PowerPoint[];
    fromMs: number;
    toMs: number;
    gaps: readonly Gap[];
    tz: string;
    label: string;
    /** The line's colour: the machine's own. */
    colour: string;
    bands?: readonly ChartBand[];
    /** Wheel, trackpad and pinch steps over the plot (008). */
    onGesture?: (g: Gesture) => void;
}) {
    const [hover, setHover] = useState<PowerPoint | null>(null);
    const clip = useId();
    const plot = useRef<HTMLDivElement>(null);
    useChartGestures(plot, onGesture);
    const span = Math.max(1, toMs - fromMs);
    const top = scaleTop(
        points.reduce(
            (m, p) =>
                p.ts_ms >= fromMs && p.ts_ms <= toMs
                    ? Math.max(m, p.power_w)
                    : m,
            0,
        ),
    );
    const x = (ms: number) => ((ms - fromMs) / span) * W;
    const y = (w: number) => H - (Math.min(w, top) / top) * H;

    const paths = useMemo(
        () =>
            runs(points, gaps).map((run) => {
                const line = run
                    .map(
                        (p, i) =>
                            `${i ? 'L' : 'M'}${x(p.ts_ms).toFixed(1)} ${y(p.power_w).toFixed(1)}`,
                    )
                    .join('');
                const first = x(run[0].ts_ms).toFixed(1);
                const last = x(run[run.length - 1].ts_ms).toFixed(1);

                return { line, area: `${line}L${last} ${H}L${first} ${H}Z` };
            }),
        // x and y follow from these.
        // eslint-disable-next-line react-hooks/exhaustive-deps
        [points, gaps, fromMs, span, top],
    );

    const pick = (e: PointerEvent<HTMLDivElement>) => {
        if (points.length === 0) {
            return;
        }

        const box = e.currentTarget.getBoundingClientRect();
        const at = fromMs + ((e.clientX - box.left) / box.width) * span;
        let lo = 0;
        let hi = points.length - 1;

        while (lo < hi) {
            const mid = (lo + hi) >> 1;

            if (points[mid].ts_ms < at) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }

        const near =
            lo > 0 && at - points[lo - 1].ts_ms < points[lo].ts_ms - at
                ? points[lo - 1]
                : points[lo];
        setHover(near.ts_ms >= fromMs && near.ts_ms <= toMs ? near : null);
    };

    const pct = (v: number, of: number) => `${(v / of) * 100}%`;
    const boxes = bandBoxes(bands, fromMs, toMs, W);

    return (
        <figure className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-2">
            <div
                aria-hidden="true"
                className="relative w-14 text-right text-xs text-muted-foreground tabular-nums"
            >
                {Array.from({ length: TICKS + 1 }, (_, i) => (
                    <span
                        key={i}
                        className="absolute right-0 -translate-y-1/2"
                        style={{ top: pct(TICKS - i, TICKS) }}
                    >
                        {wattsText((top / TICKS) * i)}
                    </span>
                ))}
            </div>

            <div
                ref={plot}
                data-chart
                data-from-ms={Math.round(fromMs)}
                data-to-ms={Math.round(toMs)}
                className="relative h-56 touch-pan-y md:h-72"
                onPointerMove={pick}
                onPointerDown={pick}
                onPointerLeave={() => setHover(null)}
            >
                <svg
                    role="img"
                    aria-label={label}
                    viewBox={`0 0 ${W} ${H}`}
                    preserveAspectRatio="none"
                    className="absolute inset-0 size-full overflow-visible"
                >
                    <defs>
                        <clipPath id={clip}>
                            <rect x={0} y={-H} width={W} height={3 * H} />
                        </clipPath>
                    </defs>
                    {boxes.map((b, i) => (
                        <rect
                            key={`band${i}`}
                            data-band
                            x={b.x}
                            width={b.w}
                            y={0}
                            height={H}
                            className="fill-muted-foreground/10"
                        />
                    ))}
                    {Array.from({ length: TICKS + 1 }, (_, i) => (
                        <line
                            key={i}
                            x1={0}
                            x2={W}
                            y1={(H / TICKS) * i}
                            y2={(H / TICKS) * i}
                            className="stroke-border"
                            vectorEffect="non-scaling-stroke"
                        />
                    ))}
                    {paths.map((p, i) => (
                        <g key={i} clipPath={`url(#${clip})`}>
                            <path
                                d={p.area}
                                style={{ fill: colour }}
                                className="opacity-28"
                            />
                            <path
                                d={p.line}
                                className="fill-none"
                                style={{ stroke: colour }}
                                strokeWidth={2.5}
                                strokeLinejoin="round"
                                vectorEffect="non-scaling-stroke"
                            />
                        </g>
                    ))}
                </svg>

                {hover && (
                    <>
                        <span
                            aria-hidden="true"
                            className="pointer-events-none absolute inset-y-0 w-px bg-foreground/40"
                            style={{ left: pct(hover.ts_ms - fromMs, span) }}
                        />
                        <span
                            role="status"
                            className="pointer-events-none absolute top-1 rounded-md border bg-popover px-2 py-1 text-xs whitespace-nowrap text-popover-foreground tabular-nums shadow-sm"
                            style={{
                                left: pct(hover.ts_ms - fromMs, span),
                                transform:
                                    hover.ts_ms - fromMs > span / 2
                                        ? 'translateX(calc(-100% - 6px))'
                                        : 'translateX(6px)',
                            }}
                        >
                            {timeOfDay(hover.ts_ms, tz)} ·{' '}
                            {wattsText(hover.power_w)}
                        </span>
                    </>
                )}
            </div>

            <div
                aria-hidden="true"
                className="relative col-start-2 mt-1 h-4 text-xs text-muted-foreground tabular-nums"
            >
                {Array.from({ length: TICKS + 1 }, (_, i) => (
                    <span
                        key={i}
                        className="absolute whitespace-nowrap"
                        style={{
                            left: pct(i, TICKS),
                            transform:
                                i === 0
                                    ? undefined
                                    : i === TICKS
                                      ? 'translateX(-100%)'
                                      : 'translateX(-50%)',
                        }}
                    >
                        {timeOfDay(fromMs + (span / TICKS) * i, tz, false)}
                    </span>
                ))}
            </div>

            {boxes.length > 0 && (
                <figcaption className="sr-only">
                    Shaded on the chart:
                    <ul>
                        {boxes.map((b, i) => (
                            <li key={i}>{b.label}</li>
                        ))}
                    </ul>
                </figcaption>
            )}
        </figure>
    );
}
