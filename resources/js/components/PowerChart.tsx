import { useMemo, useState } from 'react';
import type { PointerEvent } from 'react';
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

/** Runs of points with no gap longer than `maxGapMs` between neighbours. */
export function runs(points: readonly PowerPoint[], maxGapMs: number) {
    const out: PowerPoint[][] = [];

    for (const p of points) {
        const run = out.at(-1);
        const last = run?.at(-1);

        if (run && last && p.ts_ms - last.ts_ms <= maxGapMs) {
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
 * Power over `[fromMs, toMs]` as a line; a silence longer than `maxGapMs` breaks it, so a missed
 * stretch shows as missing. Pointing at the chart reads out the nearest reading.
 */
export default function PowerChart({
    points,
    fromMs,
    toMs,
    maxGapMs,
    tz,
    label,
    bands = [],
}: {
    points: readonly PowerPoint[];
    fromMs: number;
    toMs: number;
    maxGapMs: number;
    tz: string;
    label: string;
    bands?: readonly ChartBand[];
}) {
    const [hover, setHover] = useState<PowerPoint | null>(null);
    const span = Math.max(1, toMs - fromMs);
    const top = scaleTop(points.reduce((m, p) => Math.max(m, p.power_w), 0));
    const x = (ms: number) => ((ms - fromMs) / span) * W;
    const y = (w: number) => H - (Math.min(w, top) / top) * H;

    const paths = useMemo(
        () =>
            runs(points, maxGapMs).map((run) => {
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
        [points, maxGapMs, fromMs, span, top],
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
        setHover(near);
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
                className="relative h-56 touch-none md:h-72"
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
                        <g key={i}>
                            <path d={p.area} className="fill-primary/10" />
                            <path
                                d={p.line}
                                className="fill-none stroke-primary"
                                strokeWidth={1.5}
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
                        className="absolute"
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
