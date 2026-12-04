import type { ReactNode } from 'react';
import CauseText from '@/components/CauseText';
import GapBadge from '@/components/GapBadge';
import { ShopTime } from '@/components/ShopTime';
import { durationText } from '@/lib/time';
import { cn } from '@/lib/utils';

/** Seconds in the strip under each machine (DESIGN.md "Machine Row"). */
export const STRIP_SECONDS = 60;

/** Watts at the top of the strip; a laundry heater draws about 2 kW. */
const FULL_SCALE_W = 2200;

export type MachineCardProps = {
    name: string;
    /** `recording`, `gap`, `relay_off`, `disabled` or `unassigned` (app/Support/Labels.php). */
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
    id?: string;
    className?: string;
};

/**
 * The machine row (DESIGN.md signature): the state word beside the reading that proves it, and a
 * 60-second strip where a blank is a missed second. A machine in a gap inverts to the plate.
 */
export default function MachineCard({
    name,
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
    id,
    className,
}: MachineCardProps) {
    const plate = state === 'gap';
    const sub = plate ? 'text-plate-muted' : 'text-muted-foreground';

    return (
        <article
            id={id}
            aria-label={name}
            data-state={state}
            className={cn(
                'grid grid-cols-[minmax(0,1fr)_auto] gap-x-3 gap-y-0.5 border-b px-4 py-2.5 md:px-0 md:py-4',
                plate
                    ? 'border-plate bg-plate text-plate-foreground md:px-4'
                    : 'border-border',
                className,
            )}
        >
            <div className="min-w-0">
                <h2 className="truncate text-[15px] font-semibold md:text-[17px]">
                    {name}
                </h2>
                {/* State changes are announced; readings ticking every second are not. */}
                <span aria-live="polite" className="block">
                    <GapBadge
                        state={state}
                        className={cn('text-[13px]', sub)}
                    />
                </span>
            </div>

            <div className="text-right whitespace-nowrap">
                {watts === null ? (
                    <span className={cn('text-[15px]', sub)}>No reading</span>
                ) : (
                    <>
                        <span className="text-[28px] leading-[1.1] font-semibold tracking-[-0.02em] tabular-nums md:text-[32px]">
                            {Math.round(watts).toLocaleString('en-US')}
                        </span>
                        <span className={cn('text-[13px]', sub)}> W</span>
                    </>
                )}
            </div>

            <div
                className={cn(
                    'col-span-2 flex justify-between gap-4 text-[13px]',
                    sub,
                )}
            >
                <span className="min-w-0">
                    {plate && cause ? (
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
                {!plate && ageMs != null && (
                    <span className="whitespace-nowrap">
                        {(ageMs / 1000).toFixed(1)} s ago
                    </span>
                )}
            </div>

            <Strip values={strip} plate={plate} />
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

/** 60 bottom-aligned bars scaled to power; a missed second has no bar. */
function Strip({
    values,
    plate,
}: {
    values: readonly (number | null)[];
    plate: boolean;
}) {
    const last = values.slice(-STRIP_SECONDS);
    const padded: (number | null)[] = [
        ...Array<null>(STRIP_SECONDS - last.length).fill(null),
        ...last,
    ];

    return (
        <div
            aria-hidden="true"
            data-strip
            className={cn(
                'col-span-2 mt-1.5 grid h-[18px] grid-cols-[repeat(60,minmax(0,1fr))] items-end gap-x-0.5 border-b md:h-7 md:gap-x-[3px]',
                plate ? 'border-plate-muted' : 'border-border',
            )}
        >
            {padded.map((w, i) => (
                <span
                    key={i}
                    data-missed={w === null ? '' : undefined}
                    className={plate ? 'bg-plate-foreground' : 'bg-foreground'}
                    style={{ height: barHeight(w) }}
                />
            ))}
        </div>
    );
}

function barHeight(w: number | null): string {
    if (w === null) {
        return '0';
    }

    const pct = Math.min(100, (Math.max(0, w) / FULL_SCALE_W) * 100);

    // Even an idle machine shows a 1px tick, so a recorded second never looks missed.
    return `max(1px, ${pct.toFixed(1)}%)`;
}
