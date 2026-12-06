import { Link } from '@inertiajs/react';
import { CheckIcon } from 'lucide-react';
import CauseText from '@/components/CauseText';
import { ShopTime } from '@/components/ShopTime';
import { Badge } from '@/components/ui/badge';
import { statusText, useLabels } from '@/lib/labels';
import { durationText } from '@/lib/time';
import { cn } from '@/lib/utils';
import type { MachineStatus } from '@/types';

type Props = {
    status: MachineStatus;
    /** The server clock, for the ticking duration. */
    nowMs: number;
    /** The shop's time zone. */
    tz: string;
};

const VARIANTS: Record<string, 'default' | 'secondary' | 'destructive'> = {
    running: 'default',
    finished: 'secondary',
    offline: 'destructive',
};

/**
 * A machine's one status (spec 009). The word is announced when it changes; the duration beside
 * it ticks every second, so it sits outside the live region (FR-011).
 */
export default function MachineStatusBadge({ status, nowMs, tz }: Props) {
    const labels = useLabels();
    const { code, since_ms } = status;
    const quiet = !(code in VARIANTS) && code !== 'idle';

    return (
        <span className="flex flex-wrap items-center gap-1.5">
            <span aria-live="polite">
                <Badge
                    data-status={code}
                    variant={VARIANTS[code] ?? 'outline'}
                    className={cn('gap-1.5', quiet && 'text-muted-foreground')}
                >
                    {code === 'running' && (
                        <span
                            aria-hidden="true"
                            className="size-1.5 rounded-full bg-primary-foreground motion-safe:animate-pulse"
                        />
                    )}
                    {code === 'finished' && <CheckIcon aria-hidden="true" />}
                    {statusText(labels, code)}
                </Badge>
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
        <span className="text-sm text-muted-foreground">{children}</span>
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

/** Under an Offline status: why, what to do, and whether a cycle was cut (009 FR-005). */
export function OfflineDetail({ status }: { status: MachineStatus }) {
    return (
        <span className="flex flex-col items-start">
            {status.cause && <CauseText code={status.cause} />}
            {status.cycle && <span>A cycle was running</span>}
            {status.next && (
                <Link
                    href={status.next.href}
                    className="inline-flex min-h-11 items-center font-medium text-foreground underline underline-offset-4"
                >
                    {status.next.text}
                </Link>
            )}
        </span>
    );
}
