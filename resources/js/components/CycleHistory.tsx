import { Link } from '@inertiajs/react';
import CauseText from '@/components/CauseText';
import CycleBadge from '@/components/CycleBadge';
import { wattsText } from '@/components/PowerChart';
import { timeOfDay } from '@/lib/time';
import type { CycleHistory as History, HistoryItem } from '@/types';

/** `2026-12-05` as `Sat, 5 Dec 2026`; the date is already the shop's local day. */
export function dayText(date: string): string {
    return new Intl.DateTimeFormat('en-GB', {
        weekday: 'short',
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        timeZone: 'UTC',
    }).format(new Date(`${date}T00:00:00Z`));
}

/** `5 cycles`, `1 cycle`. */
export function cyclesText(n: number): string {
    return n === 1 ? '1 cycle' : `${n} cycles`;
}

function span(from: number, to: number | null, tz: string): string {
    const start = timeOfDay(from, tz, false);

    return to === null
        ? `${start} – now`
        : `${start} – ${timeOfDay(to, tz, false)}`;
}

function energy(wh: number | null | undefined): string | null {
    return wh == null ? null : `${wh.toFixed(wh < 10 ? 2 : 0)} Wh`;
}

/**
 * A machine's cycles by shop-local day, newest first, with each day's count. A metering gap and
 * activity that was not a cycle show as their own uncounted rows (spec 002 FR-014, FR-016).
 */
export default function CycleHistory({
    history,
    tz,
    olderHref,
    refusal,
}: {
    history: History;
    tz: string;
    /** The page for `?before=`; none when nothing is older. */
    olderHref: string | null;
    /** Why `?before=` was refused, if it was. */
    refusal?: string;
}) {
    return (
        <div className="space-y-4">
            {refusal && (
                <p role="alert" className="text-sm text-destructive">
                    {refusal}
                </p>
            )}
            {history.days.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                    No cycles on these days.
                </p>
            ) : (
                history.days.map((day) => (
                    <section
                        key={day.date}
                        aria-label={`${dayText(day.date)}, ${cyclesText(day.count)}`}
                        data-day={day.date}
                    >
                        <h3 className="flex items-baseline justify-between gap-4 border-b pb-2 text-sm font-medium">
                            <span>{dayText(day.date)}</span>
                            <span className="text-muted-foreground tabular-nums">
                                {cyclesText(day.count)}
                            </span>
                        </h3>
                        <ul className="divide-y">
                            {day.items.map((item, i) => (
                                <Row key={i} item={item} tz={tz} />
                            ))}
                        </ul>
                    </section>
                ))
            )}
            {olderHref && (
                <Link
                    href={olderHref}
                    className="inline-flex min-h-11 items-center text-sm font-medium underline underline-offset-4"
                >
                    Older days
                </Link>
            )}
        </div>
    );
}

function Row({ item, tz }: { item: HistoryItem; tz: string }) {
    const row =
        'flex flex-wrap items-center justify-between gap-x-4 gap-y-1 py-2 text-sm';

    if (item.type === 'cycle') {
        const c = item.cycle;
        const facts = [
            energy(c.energy_wh),
            c.peak_w != null ? `peak ${wattsText(c.peak_w)}` : null,
        ].filter(Boolean);

        return (
            <li className={row} data-item="cycle">
                <span className="flex min-w-0 flex-wrap items-center gap-2">
                    <span className="tabular-nums">
                        {span(c.started_ms, c.ended_ms, tz)}
                    </span>
                    <CycleBadge cycle={c} />
                </span>
                {facts.length > 0 && (
                    <span className="text-muted-foreground tabular-nums">
                        {facts.join(' · ')}
                    </span>
                )}
            </li>
        );
    }

    if (item.type === 'gap') {
        return (
            <li className={row} data-item="gap">
                <span className="flex min-w-0 flex-wrap items-center gap-2">
                    <span className="tabular-nums">
                        {span(item.started_ms, item.ended_ms, tz)}
                    </span>
                    <span>
                        Not recording:{' '}
                        {item.cause ? (
                            <CauseText code={item.cause} />
                        ) : (
                            'cause not known'
                        )}
                    </span>
                </span>
                <span className="text-muted-foreground">Not counted</span>
            </li>
        );
    }

    return (
        <li className={row} data-item="unrecognised">
            <span className="flex min-w-0 flex-wrap items-center gap-2">
                <span className="tabular-nums">
                    {span(item.started_ms, item.ended_ms, tz)}
                </span>
                <span>Activity that was not a cycle</span>
            </span>
            <span className="text-muted-foreground tabular-nums">
                {[
                    energy(item.energy_wh),
                    `peak ${wattsText(item.peak_w)}`,
                ].join(' · ')}
            </span>
        </li>
    );
}
