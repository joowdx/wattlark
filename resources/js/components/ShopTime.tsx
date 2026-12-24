import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import { useNow } from '@/hooks/useNow';
import { dayText, localDate, timeOfDay, zone } from '@/lib/time';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

/**
 * A time in the shop's zone, named by the zone (005 FR-010): `2:07:32 PM Asia/Manila`.
 */
export function ShopTime({
    ms,
    tz,
    seconds = true,
    showZone = true,
    nowMs,
    className,
}: {
    ms: number;
    tz: string;
    seconds?: boolean;
    showZone?: boolean;
    /** When given, a time on another day than this one gets its day: `Dec 3, 6:40 PM`. */
    nowMs?: number;
    className?: string;
}) {
    const z = zone(tz);
    const valid = Number.isFinite(ms);
    const otherDay =
        valid &&
        nowMs !== undefined &&
        localDate(ms, z) !== localDate(nowMs, z);

    return (
        <time
            dateTime={valid ? new Date(ms).toISOString() : undefined}
            className={cn('tabular-nums', className)}
        >
            {otherDay && `${dayText(ms, z)}, `}
            {timeOfDay(ms, z, seconds)}
            {showZone ? ` ${z}` : ''}
        </time>
    );
}

/** A time in a list, to the minute and without its zone; it carries its day when that is not today. */
export function DayTime({
    ms,
    tz,
    className,
}: {
    ms: number;
    tz: string;
    className?: string;
}) {
    const { frame } = usePage<SharedProps>().props;

    return (
        <ShopTime
            ms={ms}
            tz={tz}
            seconds={false}
            showZone={false}
            nowMs={frame?.server_now_ms}
            className={className}
        />
    );
}

/** The shop's clock, moving every second; `serverNowMs` corrects a browser clock that is off. */
export function ShopClock({
    tz,
    serverNowMs,
    seconds = false,
    className,
}: {
    tz: string;
    serverNowMs?: number;
    seconds?: boolean;
    className?: string;
}) {
    // Without a server time the browser clock stands in: no offset.
    const [mountMs] = useState(() => Date.now());
    const now = useNow(serverNowMs ?? mountMs, seconds ? 1000 : 15_000);

    return (
        <ShopTime ms={now} tz={tz} seconds={seconds} className={className} />
    );
}
