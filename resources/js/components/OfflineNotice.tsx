import { usePage } from '@inertiajs/react';
import { WifiOff } from 'lucide-react';
import { useState } from 'react';
import { ShopTime } from '@/components/ShopTime';
import { localDateRangeMs } from '@/lib/time';
import type { SharedProps } from '@/types';

/**
 * One line for each tablet that is offline and may still bring sales into a period that ends at
 * `endMs`, or with `lastDay` at the end of that shop day; null has no end (013 AS6-1).
 */
export default function OfflineNotice(
    period: { endMs: number | null } | { lastDay: string | null },
) {
    const { offlineDevices, currentShop } = usePage<SharedProps>().props;
    const [nowMs] = useState(() => Date.now());

    if (!currentShop) {
        return null;
    }

    const tz = currentShop.time_zone;
    const end =
        'endMs' in period
            ? period.endMs
            : localDateRangeMs(null, period.lastDay, tz)[1];
    const away = (offlineDevices ?? []).filter(
        (d) => end === null || d.last_seen_ms === null || end > d.last_seen_ms,
    );

    return away.map((d) => (
        <p
            key={d.name}
            className="flex items-start gap-2 text-sm text-destructive-foreground"
        >
            <WifiOff aria-hidden className="mt-0.5 size-4 flex-none" />
            <span>
                {d.name} is offline
                {d.last_seen_ms !== null && (
                    <>
                        {' since '}
                        <ShopTime
                            ms={d.last_seen_ms}
                            tz={tz}
                            seconds={false}
                            showZone={false}
                            nowMs={nowMs}
                        />
                    </>
                )}
                . Sales may be missing.
            </span>
        </p>
    ));
}
