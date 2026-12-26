import { useMemo } from 'react';
import { useLiveShop } from '@/hooks/useLiveShop';
import type { ChannelLive } from '@/hooks/useLiveShop';
import type { MeterRow } from '@/types';

/** The watts of a channel now; null when nothing is read. */
export type PowerNow = (channelId: string) => number | null;

/** The power of every channel of the shop's meters, as it changes. */
export function usePowerNow(
    shopId: string,
    meters: MeterRow[],
    clock: { serverNowMs: number; thresholdMs: number },
): PowerNow {
    const initial = useMemo(
        () =>
            Object.fromEntries(
                meters
                    .flatMap((meter) => meter.channels)
                    .map(({ id, last_reading }): [string, ChannelLive] => [
                        id,
                        { reading: last_reading ?? undefined },
                    ]),
            ),
        [meters],
    );
    const live = useLiveShop(shopId, { ...clock, initial });

    return (id) => {
        const { state, reading } = live.channel(id);
        const stopped = ['gap', 'disabled'].includes(state?.state ?? '');

        return reading && !stopped && !live.isStale(id)
            ? reading.power_w
            : null;
    };
}
