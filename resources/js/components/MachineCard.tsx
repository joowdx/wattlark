import { Link } from '@inertiajs/react';
import CycleBadge from '@/components/CycleBadge';
import GapBadge from '@/components/GapBadge';
import MachineStatusBadge, {
    OfflineDetail,
} from '@/components/MachineStatusBadge';
import { cn } from '@/lib/utils';
import type { MachineStatus } from '@/types';

/** Seconds in the strip under each machine. */
export const STRIP_SECONDS = 60;

/** The least watts at the top of a strip, so standby stays a tick instead of filling it. */
const MIN_FULL_SCALE_W = 500;

export type MachineCardProps = {
    name: string;
    /** The machine's readings page; the name links there. */
    href?: string;
    /** The machine's one status from the server (spec 009); `null` for a plug on no machine. */
    status: MachineStatus | null;
    /** The plug-level state code; it words only a plug on no machine. */
    state?: string;
    /** The live reading; `null` when there is none to show (a gap, a stale value, no plug). */
    watts: number | null;
    volts?: number | null;
    amps?: number | null;
    /** How old the reading is, in ms. */
    ageMs?: number | null;
    /** The server clock, for the running durations. */
    nowMs: number;
    /** The shop's time zone. */
    tz: string;
    /** Watts for each of the last 60 seconds, oldest first; `null` is a missed second. */
    strip: readonly (number | null)[];
    /** Cycles started since local midnight; omitted where cycles are not shown. */
    cyclesToday?: number | null;
    id?: string;
    className?: string;
};

/**
 * A machine as a card: its one status beside the reading that proves it, and a 60-second strip
 * where a blank is a missed second. An Offline machine gets a destructive border.
 */
export default function MachineCard({
    name,
    href,
    status,
    state,
    watts,
    volts,
    amps,
    ageMs,
    nowMs,
    tz,
    strip,
    cyclesToday,
    id,
    className,
}: MachineCardProps) {
    const offline = status ? status.code === 'offline' : state === 'gap';
    const notes =
        status?.cycle && status.code !== 'offline' ? status.cycle : null;

    return (
        <article
            id={id}
            aria-label={name}
            data-state={state}
            className={cn(
                'grid grid-cols-[minmax(0,1fr)_auto] gap-x-3 gap-y-1 rounded-xl border bg-card p-4 text-card-foreground shadow-xs',
                offline && 'border-destructive/60 dark:border-destructive',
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
                <div className="mt-2">
                    {status ? (
                        <MachineStatusBadge
                            status={status}
                            nowMs={nowMs}
                            tz={tz}
                        />
                    ) : (
                        <span aria-live="polite">
                            <GapBadge state={state ?? 'unassigned'} />
                        </span>
                    )}
                </div>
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
                    {status?.code === 'offline' ? (
                        <OfflineDetail status={status} />
                    ) : (
                        electrical(volts, amps)
                    )}
                </span>
                {!offline && ageMs != null && (
                    <span className="whitespace-nowrap">
                        {(ageMs / 1000).toFixed(1)} s ago
                    </span>
                )}
            </div>

            {(notes || cyclesToday != null) && (
                <div
                    data-cycles
                    className="col-span-2 flex flex-wrap items-center justify-between gap-x-4 gap-y-1 text-sm"
                >
                    {notes ? (
                        <CycleBadge
                            cycle={notes}
                            notesOnly={notes.status !== 'incomplete'}
                        />
                    ) : (
                        <span />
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

            <Strip values={strip} gap={offline} />
        </article>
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
