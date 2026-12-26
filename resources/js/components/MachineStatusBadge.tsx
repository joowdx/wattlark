import { Link } from '@inertiajs/react';
import { CheckIcon } from 'lucide-react';
import CauseText from '@/components/CauseText';
import { ShopTime } from '@/components/ShopTime';
import { fixFor } from '@/lib/fixes';
import { statusText, useLabels } from '@/lib/labels';
import { durationText } from '@/lib/time';
import { cn } from '@/lib/utils';
import type { MachineStatus } from '@/types';
import type { StatusMeter } from '@/types/status';

type Props = {
    status: MachineStatus;
    /** The server clock, for the ticking duration. */
    nowMs: number;
    /** The shop's time zone. */
    tz: string;
};

const INK: Record<string, string> = {
    running: 'text-foreground',
    finished: 'text-good',
    offline: 'text-destructive-foreground',
    no_meter: 'text-warning',
    no_reading: 'text-warning',
};

/**
 * A machine's one status (spec 009). The word is announced when it changes; the duration beside
 * it ticks every second, so it sits outside the live region (FR-011).
 */
export default function MachineStatusBadge({ status, nowMs, tz }: Props) {
    const labels = useLabels();
    const { code, since_ms } = status;

    return (
        <span className="flex flex-wrap items-center gap-x-1.5 text-muted-foreground">
            <span aria-live="polite">
                <span
                    data-status={code}
                    className={cn(
                        'inline-flex items-center gap-1 text-sm font-semibold',
                        INK[code] ?? 'text-muted-foreground',
                    )}
                >
                    {code === 'finished' && (
                        <CheckIcon aria-hidden="true" className="size-4" />
                    )}
                    {statusText(labels, code)}
                </span>
            </span>
            <Since code={code} sinceMs={since_ms} nowMs={nowMs} tz={tz} />
        </span>
    );
}

function Since({
    code,
    sinceMs,
    nowMs,
    tz,
}: {
    code: string;
    sinceMs: number;
    nowMs: number;
    tz: string;
}) {
    const text = (children: React.ReactNode) => (
        <span className="text-sm">{children}</span>
    );

    switch (code) {
        case 'running':
            return text(<>· {durationText(nowMs - sinceMs)}</>);
        case 'finished':
            return text(<>· {durationText(nowMs - sinceMs)} ago</>);
        case 'offline':
        case 'no_reading':
            return text(
                <>
                    since{' '}
                    <ShopTime
                        ms={sinceMs}
                        tz={tz}
                        seconds={false}
                        showZone={false}
                        nowMs={nowMs}
                    />
                </>,
            );
        default:
            return null;
    }
}

/**
 * On the machine's own page, under a status that says it is not read: why, whether a cycle was
 * cut, and what to do (009 FR-005), in the words of Status.
 */
export function OfflineDetail({
    status,
    machine,
    meter,
}: {
    status: MachineStatus;
    /** Its name. */
    machine: string;
    meter: StatusMeter | null;
}) {
    const { advice, button } = fixFor(status, [machine], meter);

    return (
        <>
            <p>
                {status.cause && <CauseText code={status.cause} />}
                {status.cause && status.cycle && ' · '}
                {status.cycle && <span>A cycle was running</span>}
            </p>
            <p>
                {advice}
                {button && status.next && (
                    <>
                        {' '}
                        <Link
                            href={status.next.href}
                            className="-my-3 inline-flex min-h-11 items-center font-semibold text-foreground underline underline-offset-4"
                        >
                            {button}
                        </Link>
                    </>
                )}
            </p>
        </>
    );
}
