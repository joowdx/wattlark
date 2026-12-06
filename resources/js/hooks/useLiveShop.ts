import { router } from '@inertiajs/react';
import { useCallback, useEffect, useMemo, useSyncExternalStore } from 'react';
import { shopLiveFeeds } from '@/lib/routes';
import { useNow } from '@/hooks/useNow';
import type { Cycle, MachineStatus } from '@/types';

// Live values on the status page (research R21) from `GET /shops/{id}/live`.
// This hook is the only client of that stream.

/**
 * A `state` event: `recording`, `gap`, `relay_off` or `disabled` since `since_ms`, with the
 * machine's status as the server derived it (spec 009; absent for a plug on no machine).
 */
export type LiveState = {
    device_id?: string;
    gap_cause: string | null;
    machine_id?: string | null;
    since_ms: number;
    state: string;
    status?: MachineStatus;
};

/** A `reading` event; the page props seed only `ts_ms` and `power_w`. */
export type LiveReading = {
    current_a?: number | null;
    device_id?: string;
    machine_id?: string | null;
    power_w: number;
    relay_on?: boolean | null;
    ts_ms: number;
    voltage_v?: number | null;
};

export type DeviceLive = {
    state?: LiveState;
    reading?: LiveReading;
};

/** A machine's open cycle and today's count, from the page props and then `cycle` events. */
export type MachineLive = {
    cycle: Cycle | null;
    cycles_today: number;
};

/** A `cycle` event: sent when a cycle opens, is flagged and closes. */
export type LiveCycle = MachineLive & {
    cycle: Cycle;
    device_id: string;
    machine_id: string;
};

type Snapshot = {
    connected: boolean;
    devices: Readonly<Record<string, DeviceLive>>;
    machines: Readonly<Record<string, MachineLive>>;
};

/** The machine after a `cycle` event; a late event for an older cycle keeps the open one. */
export function applyCycle(
    before: MachineLive | undefined,
    event: LiveCycle,
): MachineLive {
    const open = event.cycle.status === 'in_progress';
    const other = before?.cycle && before.cycle.id !== event.cycle.id;

    return {
        cycle: open ? event.cycle : other ? (before?.cycle ?? null) : null,
        cycles_today: event.cycles_today,
    };
}

/** Whether a status change enters or leaves No reading, which the shop notice follows. */
export function crossesNoReading(
    before: MachineStatus | undefined,
    after: MachineStatus | undefined,
): boolean {
    return (before?.code === 'no_reading') !== (after?.code === 'no_reading');
}

/** A browser that gave up on the stream (CLOSED) is reconnected after this long. */
export const RECONNECT_MS = 3000;

const NOTHING: DeviceLive = Object.freeze({});
const NO_CYCLE: MachineLive = Object.freeze({ cycle: null, cycles_today: 0 });

function createLiveStore(
    url: string,
    initial: Record<string, DeviceLive>,
    initialMachines: Record<string, MachineLive>,
) {
    let snapshot: Snapshot = {
        connected: true,
        devices: { ...initial },
        machines: { ...initialMachines },
    };
    const listeners = new Set<() => void>();
    let source: EventSource | null = null;
    let timer: ReturnType<typeof setTimeout> | null = null;
    let running = false;

    const emit = (next: Snapshot) => {
        snapshot = next;
        listeners.forEach((l) => l());
    };

    const setConnected = (connected: boolean) => {
        if (snapshot.connected !== connected) {
            emit({ ...snapshot, connected });
        }
    };

    const merge = (ev: Event, key: 'state' | 'reading') => {
        let data: (LiveState & LiveReading) | null = null;

        try {
            data = JSON.parse((ev as MessageEvent<string>).data);
        } catch {
            return;
        }

        if (!data || typeof data.device_id !== 'string') {
            return;
        }

        const id = data.device_id;
        const before = snapshot.devices[id]?.state?.status;
        emit({
            ...snapshot,
            devices: {
                ...snapshot.devices,
                [id]: { ...snapshot.devices[id], [key]: data },
            },
        });

        // The shop notice for a server-side outage is a banner the server builds (009 R6).
        if (key === 'state' && crossesNoReading(before, data.status)) {
            router.reload({ only: ['banners'] });
        }
    };

    const mergeCycle = (ev: Event) => {
        let data: LiveCycle | null = null;

        try {
            data = JSON.parse((ev as MessageEvent<string>).data);
        } catch {
            return;
        }

        if (!data || typeof data.machine_id !== 'string' || !data.cycle) {
            return;
        }

        const id = data.machine_id;
        emit({
            ...snapshot,
            machines: {
                ...snapshot.machines,
                [id]: applyCycle(snapshot.machines[id], data),
            },
        });
    };

    const connect = () => {
        timer = null;

        if (!running) {
            return;
        }

        const es = new EventSource(url);
        source = es;
        es.addEventListener('open', () => setConnected(true));
        es.addEventListener('error', () => {
            if (source !== es) {
                return;
            }

            setConnected(false);

            // CONNECTING: the browser retries by itself. CLOSED: it gave up, so reopen here;
            // every (re)connect starts with each device's state, so the page catches up.
            if (es.readyState === EventSource.CLOSED) {
                es.close();
                source = null;
                timer = setTimeout(connect, RECONNECT_MS);
            }
        });
        es.addEventListener('state', (ev) => merge(ev, 'state'));
        es.addEventListener('reading', (ev) => merge(ev, 'reading'));
        es.addEventListener('cycle', mergeCycle);
    };

    return {
        subscribe(listener: () => void) {
            listeners.add(listener);

            return () => {
                listeners.delete(listener);
            };
        },
        getSnapshot: () => snapshot,
        start() {
            running = true;

            if (!source && !timer) {
                connect();
            }
        },
        stop() {
            running = false;

            if (timer) {
                clearTimeout(timer);
                timer = null;
            }

            source?.close();
            source = null;
        },
    };
}

export type LiveShopOptions = {
    /** `server_now_ms` from the page props. */
    serverNowMs: number;
    /** The shop's gap threshold in ms: an older reading is stale, never shown as live. */
    thresholdMs: number;
    /** Per-device values from the page props, shown before the stream says anything. */
    initial?: Record<string, DeviceLive>;
    /** Per-machine open cycle and today's count from the page props. */
    initialMachines?: Record<string, MachineLive>;
};

export function useLiveShop(
    shopId: string,
    { serverNowMs, thresholdMs, initial, initialMachines }: LiveShopOptions,
) {
    // A new store only for another shop; `initial` seeds it once.
    const store = useMemo(
        () =>
            createLiveStore(
                shopLiveFeeds.show.url(shopId),
                initial ?? {},
                initialMachines ?? {},
            ),
        // eslint-disable-next-line react-hooks/exhaustive-deps
        [shopId],
    );

    useEffect(() => {
        store.start();

        return () => store.stop();
    }, [store]);

    const snapshot = useSyncExternalStore(
        store.subscribe,
        store.getSnapshot,
        store.getSnapshot,
    );
    const now = useNow(serverNowMs);

    const device = useCallback(
        (id: string): DeviceLive => snapshot.devices[id] ?? NOTHING,
        [snapshot],
    );
    const machine = useCallback(
        (id: string): MachineLive => snapshot.machines[id] ?? NO_CYCLE,
        [snapshot],
    );
    const ageMs = useCallback(
        (id: string): number | null => {
            const ts = snapshot.devices[id]?.reading?.ts_ms;

            return ts === undefined ? null : Math.max(0, now - ts);
        },
        [snapshot, now],
    );
    const isStale = useCallback(
        (id: string): boolean => {
            const age = ageMs(id);

            return age !== null && age > thresholdMs;
        },
        [ageMs, thresholdMs],
    );

    return {
        connected: snapshot.connected,
        devices: snapshot.devices,
        now,
        device,
        machine,
        ageMs,
        isStale,
    };
}
