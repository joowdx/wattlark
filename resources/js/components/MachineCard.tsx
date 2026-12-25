import { Link } from '@inertiajs/react';
import { PlugIcon } from 'lucide-react';
import GapBadge from '@/components/GapBadge';
import MachineOrders from '@/components/MachineOrders';
import MachineStatusBadge, {
    OfflineDetail,
} from '@/components/MachineStatusBadge';
import { machineColour, MachinePicture } from '@/components/Picture';
import { cycleFlags, cycleText, useLabels } from '@/lib/labels';
import { cn } from '@/lib/utils';
import type { MachineLoad, MachineStatus } from '@/types';

/** Seconds in the strip under each machine. */
export const STRIP_SECONDS = 60;

/** The least watts at the top of a strip, so standby stays a tick instead of filling it. */
const MIN_FULL_SCALE_W = 500;

export type MachineCardProps = {
    name: string;
    /** `washer` or `dryer`, for its picture. */
    kind?: string;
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
    /** The orders in it. */
    load?: MachineLoad | null;
    id?: string;
    className?: string;
};

type Look = 'large' | 'small' | 'row';

const LOOKS: Record<Look, string> = {
    large: 'flex min-h-56 flex-col rounded-[10px] p-4.5 transition-transform hover:-translate-y-0.5 phone:min-h-48 phone:p-4',
    small: 'flex flex-col rounded-lg p-3 transition-colors hover:bg-muted phone:p-2.5',
    row: 'flex flex-wrap items-start gap-4 rounded-[10px] bg-[#1c1c1c] p-4.5 phone:p-4',
};

/** The large card's background; white text on every part of it is readable. */
const LARGE_FILL = {
    washer: 'linear-gradient(135deg, #1f66d6, #0b2c70)',
    dryer: 'linear-gradient(135deg, #c23f17, #6e1b10)',
};

/**
 * A machine as a card: its picture, its one status, the reading that proves it, and a 60-second
 * strip where a blank is a missed second. It is large while the machine runs, small while it is
 * ready, and a row with the cause and what to do when it needs a look (011 AS3-1).
 */
export default function MachineCard({
    name,
    kind,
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
    load,
    id,
    className,
}: MachineCardProps) {
    const offline = status ? status.code === 'offline' : state === 'gap';
    const notes =
        status?.cycle && status.code !== 'offline' ? status.cycle : null;
    const look: Look =
        status?.code === 'running'
            ? 'large'
            : status && needsLook(status)
              ? 'row'
              : 'small';
    const large = look === 'large';
    const machine = kind === 'dryer' ? 'dryer' : 'washer';
    const quiet = large ? 'text-foreground' : 'text-muted-foreground';

    return (
        <article
            id={id}
            aria-label={name}
            data-state={state}
            data-size={large ? 'large' : 'small'}
            style={large ? { background: LARGE_FILL[machine] } : undefined}
            className={cn(
                'relative scroll-mt-4 overflow-hidden',
                LOOKS[look],
                offline && 'border border-destructive/60',
                className,
            )}
        >
            <div
                className={cn(
                    large &&
                        'absolute -top-6 -right-6.5 w-44 rotate-14 phone:w-35',
                    look === 'small' &&
                        'mb-3 rounded-md shadow-[0_8px_24px_rgba(0,0,0,.5)]',
                    look === 'row' && 'w-16 shrink-0',
                )}
            >
                {status ? (
                    <MachinePicture
                        kind={machine}
                        status={status}
                        bare={large}
                    />
                ) : (
                    <NoMachine />
                )}
            </div>

            <div
                className={cn(
                    'relative flex min-w-0 flex-1 flex-col',
                    look === 'row' && 'basis-52',
                )}
            >
                <h3
                    className={cn(
                        'max-w-full truncate leading-tight font-semibold tracking-[-.015em]',
                        large &&
                            'max-w-[calc(100%-7.5rem)] text-[1.625rem] font-bold tracking-[-.035em]',
                        look === 'row' && 'text-[1.0625rem]',
                    )}
                >
                    {href ? (
                        <Link
                            href={href}
                            className="-my-2.5 inline-flex min-h-11 max-w-full items-center underline-offset-4 hover:underline"
                        >
                            <span className="truncate">{name}</span>
                        </Link>
                    ) : (
                        name
                    )}
                </h3>
                <div
                    className={cn(
                        'mt-0.5',
                        large &&
                            'max-w-[calc(100%-7.5rem)] *:text-foreground phone:max-w-[calc(100%-5.5rem)]',
                    )}
                >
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
                {status && look === 'row' && (
                    <div className="text-sm text-muted-foreground">
                        <OfflineDetail status={status} />
                    </div>
                )}

                {(notes || cyclesToday != null) && (
                    <div
                        data-cycles
                        className={cn(
                            'mt-0.5 flex flex-col items-start gap-1 text-sm',
                            quiet,
                            large && 'max-w-[calc(100%-7.5rem)]',
                        )}
                    >
                        {cyclesToday != null && (
                            <span className="whitespace-nowrap">
                                {cyclesToday === 1
                                    ? '1 cycle today'
                                    : `${cyclesToday} cycles today`}
                            </span>
                        )}
                        {notes && <CycleNotes cycle={notes} />}
                    </div>
                )}

                {load && (
                    <MachineOrders
                        load={load}
                        className={cn(
                            'mt-1 text-sm',
                            large && 'max-w-[calc(100%-7.5rem)]',
                        )}
                    />
                )}

                <div
                    className={cn(
                        'mt-auto flex flex-wrap items-end justify-between gap-x-4',
                        large ? 'pt-4' : 'pt-2',
                    )}
                >
                    {watts === null ? (
                        status?.code !== 'no_plug' && (
                            <span className={cn('text-sm', quiet)}>
                                No reading
                            </span>
                        )
                    ) : (
                        <span
                            className={cn(
                                'leading-none font-bold whitespace-nowrap',
                                large
                                    ? 'text-[2.5rem] tracking-[-.05em]'
                                    : 'text-xl tracking-[-.03em]',
                            )}
                        >
                            {Math.round(watts).toLocaleString('en-US')} W
                        </span>
                    )}
                    <span
                        className={cn(
                            'flex flex-wrap gap-x-3 text-sm',
                            quiet,
                            !large && 'mt-1 w-full justify-between',
                        )}
                    >
                        <span>{electrical(volts, amps)}</span>
                        {!offline && ageMs != null && (
                            <span className="whitespace-nowrap">
                                {(ageMs / 1000).toFixed(1)} s ago
                            </span>
                        )}
                    </span>
                </div>

                {status?.code !== 'no_plug' && (
                    <Strip
                        values={strip}
                        gap={offline}
                        colour={large ? '#fff' : machineColour(machine)}
                        tall={large}
                    />
                )}
            </div>
        </article>
    );
}

/**
 * What went wrong with the cycle, a line for each. Its profile is not one of them: that says
 * nothing of this cycle (019 R16).
 */
function CycleNotes({ cycle }: { cycle: NonNullable<MachineStatus['cycle']> }) {
    const labels = useLabels();
    const flags = cycleFlags({ ...cycle, profile_not_validated: false });

    return (
        <>
            {cycle.incomplete_reason && (
                <span data-note>
                    {cycleText(labels, 'incomplete')}:{' '}
                    {cycleText(labels, cycle.incomplete_reason)}
                </span>
            )}
            {flags.map((flag) => (
                <span key={flag} data-note>
                    {cycleText(labels, flag)}
                </span>
            ))}
        </>
    );
}

/** Whether somebody has to do something before this machine can be read. */
export function needsLook({ code }: MachineStatus): boolean {
    return code === 'offline' || code === 'no_plug' || code === 'no_reading';
}

/** A plug on no machine has no machine to draw. */
function NoMachine() {
    return (
        <div
            aria-hidden="true"
            className="flex aspect-square items-center justify-center rounded-md bg-secondary text-muted-foreground"
        >
            <PlugIcon className="size-1/3" />
        </div>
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
    colour,
    tall,
}: {
    values: readonly (number | null)[];
    gap: boolean;
    colour: string;
    tall: boolean;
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
            style={{ color: gap ? 'var(--destructive)' : colour }}
            className={cn(
                'mt-2.5 grid grid-cols-[repeat(60,minmax(0,1fr))] items-end gap-px border-b border-current/30',
                tall ? 'h-9 gap-x-0.5' : 'h-6',
            )}
        >
            {padded.map((w, i) => (
                <span
                    key={i}
                    data-missed={w === null ? '' : undefined}
                    className="rounded-t-[1px] bg-current opacity-85"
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
