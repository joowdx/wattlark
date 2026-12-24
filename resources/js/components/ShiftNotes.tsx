import { Link } from '@inertiajs/react';
import { useState } from 'react';
import { ShopTime } from '@/components/ShopTime';
import { shifts } from '@/lib/routes';
import { cn } from '@/lib/utils';
import type { ShiftSummary } from '@/types';

/** The other shifts open at the same time, and when the shift's tablets were offline (013 AS6-1, AS6-3). */
export default function ShiftNotes({
    shift,
    tz,
    className,
}: {
    shift: ShiftSummary;
    tz: string;
    className?: string;
}) {
    const [nowMs] = useState(() => Date.now());
    const time = (ms: number) => (
        <ShopTime
            ms={ms}
            tz={tz}
            seconds={false}
            showZone={false}
            nowMs={nowMs}
        />
    );

    if (shift.overlaps.length + shift.offline.length === 0) {
        return null;
    }

    return (
        <ul
            className={cn(
                'flex flex-col gap-1 text-sm whitespace-normal text-muted-foreground',
                className,
            )}
        >
            {shift.overlaps.map((o) => (
                <li key={o.id}>
                    Overlapped with{' '}
                    <Link
                        href={shifts.show.url(o.id)}
                        className="underline underline-offset-4"
                    >
                        {o.attendant}'s shift
                    </Link>
                    {', '}
                    {o.to_ms === null ? (
                        <>since {time(o.from_ms)}</>
                    ) : (
                        <>
                            {time(o.from_ms)} to {time(o.to_ms)}
                        </>
                    )}
                </li>
            ))}
            {shift.offline.map((o) => (
                <li key={`${o.device} ${o.from_ms}`}>
                    {o.device} offline from {time(o.from_ms)} to {time(o.to_ms)}
                    {o.late_sales > 0 &&
                        ` · ${o.late_sales === 1 ? '1 sale' : `${o.late_sales} sales`} arrived later`}
                </li>
            ))}
        </ul>
    );
}
