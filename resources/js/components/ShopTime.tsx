import { useState } from 'react';
import { useNow } from '@/hooks/useNow';
import { timeOfDay, zone } from '@/lib/time';
import { cn } from '@/lib/utils';

/**
 * A time in the shop's zone, named by the zone (005 FR-010; DESIGN.md "show times in the shop's
 * time zone and name the zone"): `14:07:32 Asia/Manila`.
 */
export function ShopTime({
    ms,
    tz,
    seconds = true,
    showZone = true,
    className,
}: {
    ms: number;
    tz: string;
    seconds?: boolean;
    showZone?: boolean;
    className?: string;
}) {
    const z = zone(tz);
    const valid = Number.isFinite(ms);

    return (
        <time
            dateTime={valid ? new Date(ms).toISOString() : undefined}
            className={cn('tabular-nums', className)}
        >
            {timeOfDay(ms, z, seconds)}
            {showZone ? ` ${z}` : ''}
        </time>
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
