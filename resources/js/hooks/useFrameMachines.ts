import { useMemo } from 'react';
import { useLiveShop } from '@/hooks/useLiveShop';
import type { DeviceLive } from '@/hooks/useLiveShop';
import type { CurrentShop, Frame, FrameMachine, MachineStatus } from '@/types';

export type LiveMachine = FrameMachine & {
    /** What it draws now; null when that is not known. */
    watts: number | null;
};

/** The frame's machines as they are now, with the server's time (011 US3). */
export function useFrameMachines(
    shop: CurrentShop,
    frame: Frame,
): { machines: LiveMachine[]; now: number } {
    const initial = useMemo(
        () =>
            Object.fromEntries(
                frame.machines.flatMap((m): [string, DeviceLive][] =>
                    m.device_id && m.status
                        ? [[m.device_id, { state: seed(m.status) }]]
                        : [],
                ),
            ),
        [frame],
    );
    const live = useLiveShop(shop.id, {
        serverNowMs: frame.server_now_ms,
        thresholdMs: shop.gap_threshold_s * 1000,
        initial,
    });

    return {
        now: live.now,
        machines: frame.machines.map((m) => {
            if (!m.device_id) {
                return { ...m, watts: null };
            }

            const { state, reading } = live.device(m.device_id);
            const status = state?.status ?? m.status;
            const silent =
                state?.state === 'gap' ||
                state?.state === 'disabled' ||
                status?.code === 'offline' ||
                live.isStale(m.device_id);

            return {
                ...m,
                status,
                watts: silent ? null : (reading?.power_w ?? null),
            };
        }),
    };
}

function seed(status: MachineStatus) {
    return {
        state: status.code === 'offline' ? 'gap' : 'recording',
        gap_cause: null,
        since_ms: status.since_ms,
        status,
    };
}
