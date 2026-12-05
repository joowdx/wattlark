import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import CauseText from '@/components/CauseText';
import CycleBadge from '@/components/CycleBadge';
import GapBadge from '@/components/GapBadge';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { durationText } from '@/lib/time';
import { cn } from '@/lib/utils';
import type { Cycle } from '@/types';

/** Seconds in the strip under each machine. */
export const STRIP_SECONDS = 60;

/** The least watts at the top of a strip, so standby stays a tick instead of filling it. */
const MIN_FULL_SCALE_W = 500;

export type MachineCardProps = {
    name: string;
    /** The machine's readings page; the name links there. */
    href?: string;
    /** `recording`, `gap`, `relay_off`, `disabled` or `unassigned` (src/http/resources/labels.rs). */
    state: string;
    /** The live reading; `null` when there is none to show (a gap, a stale value, no plug). */
    watts: number | null;
    volts?: number | null;
    amps?: number | null;
    /** How old the reading is, in ms. */
    ageMs?: number | null;
    /** While in a gap: its cause code and its start. */
    cause?: string | null;
    sinceMs?: number | null;
    /** The server clock, for the running length of a gap. */
    nowMs: number;
    /** The shop's time zone. */
    tz: string;
    /** Watts for each of the last 60 seconds, oldest first; `null` is a missed second. */
    strip: readonly (number | null)[];
    /** A next step under a gap's cause, e.g. the "Scan its IP" link. */
    hint?: ReactNode;
    /** The open cycle, if any (spec 002). */
    cycle?: Cycle | null;
    /** Cycles started since local midnight; omitted where cycles are not shown. */
    cyclesToday?: number | null;
    id?: string;
    className?: string;
};

/**
 * A machine as a card: the state badge beside the reading that proves it, and a 60-second strip
 * where a blank is a missed second. A machine in a gap gets a destructive border.
 */
export default function MachineCard({
    name,
    href,
    state,
    watts,
    volts,
    amps,
    ageMs,
    cause,
    sinceMs,
    nowMs,
    tz,
    strip,
    hint,
    cycle,
    cyclesToday,
    id,
    className,
}: MachineCardProps) {
    const gap = state === 'gap';
    // Only a recording machine whose cycles are followed can say whether it runs.
    const activity =
        state === 'recording' && (cycle !== undefined || cyclesToday != null)
            ? cycle
                ? 'running'
                : 'idle'
            : null;

    return (
        <article
            id={id}
            aria-label={name}
            data-state={state}
            className={cn(
                'grid grid-cols-[minmax(0,1fr)_auto] gap-x-3 gap-y-1 rounded-xl border bg-card p-4 text-card-foreground shadow-xs',
                gap && 'border-destructive/60 dark:border-destructive',
                className,
            )}
        >
            <div className="min-w-0">
                <h2 className="truncate leading-none font-semibold">
                    {href ? (
                        <Link
                            href={href}
                            className="-my-3.5 inline-flex min-h-11 max-w-full items-center underline-offset-4 hover:underline"
                        >
                            <span className="truncate">{name}</span>
                        </Link>
                    ) : (
                        name
                    )}
                </h2>
                {/* State changes are announced; readings ticking every second are not. */}
                <span
                    aria-live="polite"
                    className="mt-2 flex flex-wrap items-center gap-1.5"
                >
                    <GapBadge state={state} />
                    {activity && <ActivityBadge activity={activity} />}
                </span>
            </div>

            <div className="text-right whitespace-nowrap">
                {watts === null ? (
                    <span className="text-sm text-muted-foreground">
                        No reading
                    </span>
                ) : (
                    <>
                        <span className="text-2xl font-semibold tracking-tight tabular-nums md:text-3xl">
                            {Math.round(watts).toLocaleString('en-US')}
                        </span>
                        <span className="text-sm text-muted-foreground">
                            {' '}
                            W
                        </span>
                    </>
                )}
            </div>

            <div className="col-span-2 flex justify-between gap-4 text-sm text-muted-foreground">
                <span className="min-w-0">
                    {gap && cause ? (
                        <>
                            <CauseText code={cause} />
                            {sinceMs != null && (
                                <span className="block">
                                    Since{' '}
                                    <ShopTime
                                        ms={sinceMs}
                                        tz={tz}
                                        showZone={false}
                                    />
                                    , {durationText(nowMs - sinceMs)}
                                </span>
                            )}
                            {hint}
                        </>
                    ) : (
                        electrical(volts, amps)
                    )}
                </span>
                {!gap && ageMs != null && (
                    <span className="whitespace-nowrap">
                        {(ageMs / 1000).toFixed(1)} s ago
                    </span>
                )}
            </div>

            {(cycle || cyclesToday != null) && (
                <div
                    data-cycles
                    aria-live="polite"
                    className="col-span-2 flex flex-wrap items-center justify-between gap-x-4 gap-y-1 text-sm"
                >
                    {cycle ? (
                        <span className="flex min-w-0 flex-wrap items-center gap-1.5">
                            <span>
                                Cycle in progress since{' '}
                                <ShopTime
                                    ms={cycle.started_ms}
                                    tz={tz}
                                    showZone={false}
                                />
                            </span>
                            <CycleBadge cycle={cycle} notesOnly />
                        </span>
                    ) : (
                        <span className="text-muted-foreground">
                            No cycle running
                        </span>
                    )}
                    {cyclesToday != null && (
                        <span className="whitespace-nowrap text-muted-foreground">
                            {cyclesToday === 1
                                ? '1 cycle today'
                                : `${cyclesToday} cycles today`}
                        </span>
                    )}
                </div>
            )}

            <Strip values={strip} gap={gap} />
        </article>
    );
}

/** Running while a cycle is open, idle between cycles; the word carries it, not the colour. */
function ActivityBadge({ activity }: { activity: 'running' | 'idle' }) {
    const running = activity === 'running';

    return (
        <Badge
            data-activity={activity}
            variant={running ? 'default' : 'secondary'}
            className="gap-1.5"
        >
            <span
                aria-hidden="true"
                className={cn(
                    'size-1.5 rounded-full',
                    running
                        ? 'bg-primary-foreground motion-safe:animate-pulse'
                        : 'bg-muted-foreground',
                )}
            />
            {running ? 'Running' : 'Idle'}
        </Badge>
    );
}

function electrical(volts?: number | null, amps?: number | null): string {
    const parts = [];

    if (volts != null) {
        parts.push(`${volts.toFixed(1)} V`);
    }

    if (amps != null) {
        parts.push(`${amps.toFixed(2)} A`);
    }

    return parts.join(' · ');
}

/** 60 bottom-aligned bars scaled to the strip's peak; a missed second has no bar. */
function Strip({
    values,
    gap,
}: {
    values: readonly (number | null)[];
    gap: boolean;
}) {
    const last = values.slice(-STRIP_SECONDS);
    const padded: (number | null)[] = [
        ...Array<null>(STRIP_SECONDS - last.length).fill(null),
        ...last,
    ];
    // Each strip tops out at its own peak: a fixed 2 kW top flattened a 300 W dryer motor.
    const fullScale = Math.max(MIN_FULL_SCALE_W, ...last.map((w) => w ?? 0));

    return (
        <div
            aria-hidden="true"
            data-strip
            className={cn(
                'col-span-2 mt-2 grid h-6 grid-cols-[repeat(60,minmax(0,1fr))] items-end gap-x-0.5 border-b border-border md:h-8 md:gap-x-[3px]',
            )}
        >
            {padded.map((w, i) => (
                <span
                    key={i}
                    data-missed={w === null ? '' : undefined}
                    className={cn(
                        'rounded-t-[1px]',
                        gap ? 'bg-destructive' : 'bg-primary',
                    )}
                    style={{ height: barHeight(w, fullScale) }}
                />
            ))}
        </div>
    );
}

function barHeight(w: number | null, fullScale: number): string {
    if (w === null) {
        return '0';
    }

    const pct = Math.min(100, (Math.max(0, w) / fullScale) * 100);

    // Even an idle machine shows a 1px tick, so a recorded second never looks missed.
    return `max(1px, ${pct.toFixed(1)}%)`;
}
