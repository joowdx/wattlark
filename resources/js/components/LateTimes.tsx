import { usePage } from '@inertiajs/react';
import { useState } from 'react';
import { ShopTime } from '@/components/ShopTime';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

/** A record arrived late when it took longer than this (013 data-model.md "Late"). */
const LATE_MS = 60_000;

/**
 * Both times of a record that arrived late, and whether its time is sure (013 AS6-1); nothing for
 * one that came at once, unless `always`.
 */
export default function LateTimes({
    ms,
    arrivedMs,
    certain,
    verb = 'Made',
    always = false,
    className,
}: {
    ms: number;
    arrivedMs: number;
    certain: boolean;
    verb?: string;
    always?: boolean;
    className?: string;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const [nowMs] = useState(() => Date.now());
    const late = always || arrivedMs - ms > LATE_MS;
    const time = (at: number) => (
        <ShopTime
            ms={at}
            tz={tz}
            seconds={false}
            showZone={false}
            nowMs={nowMs}
        />
    );

    if (!late && certain) {
        return null;
    }

    return (
        <span className={cn('block text-sm text-muted-foreground', className)}>
            {late && (
                <>
                    {verb} {time(ms)} · arrived {time(arrivedMs)}
                </>
            )}
            {late && !certain && ' · '}
            {!certain && 'Time not certain'}
        </span>
    );
}
