import { useCallback, useEffect, useMemo, useSyncExternalStore } from 'react';
import LiveController from '@/actions/App/Http/Controllers/Api/LiveController';
import { useNow } from '@/hooks/useNow';

// Live values on the status page (research R21) from `GET /api/shops/{id}/live` (compat §9).
// This hook is the only client of that stream.

/** A `state` event: `recording`, `gap`, `relay_off` or `disabled` since `since_ms`. */
export type LiveState = {
    device_id?: number;
    gap_cause: string | null;
    machine_id?: number | null;
    since_ms: number;
    state: string;
};

/** A `reading` event; the page props seed only `ts_ms` and `power_w`. */
export type LiveReading = {
    current_a?: number | null;
    device_id?: number;
    machine_id?: number | null;
    power_w: number;
    relay_on?: boolean | null;
    ts_ms: number;
    voltage_v?: number | null;
};

export type DeviceLive = {
    state?: LiveState;
    reading?: LiveReading;
};

type Snapshot = {
    connected: boolean;
    devices: Readonly<Record<number, DeviceLive>>;
};

/** A browser that gave up on the stream (CLOSED) is reconnected after this long. */
export const RECONNECT_MS = 3000;

const NOTHING: DeviceLive = Object.freeze({});

function createLiveStore(url: string, initial: Record<number, DeviceLive>) {
    let snapshot: Snapshot = { connected: true, devices: { ...initial } };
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

        if (!data || typeof data.device_id !== 'number') {
            return;
        }

        const id = data.device_id;
        emit({
            ...snapshot,
            devices: {
                ...snapshot.devices,
                [id]: { ...snapshot.devices[id], [key]: data },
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
    initial?: Record<number, DeviceLive>;
};

export function useLiveShop(
    shopId: number,
    { serverNowMs, thresholdMs, initial }: LiveShopOptions,
) {
    // A new store only for another shop; `initial` seeds it once.
    const store = useMemo(
        () => createLiveStore(LiveController.url(shopId), initial ?? {}),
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
        (id: number): DeviceLive => snapshot.devices[id] ?? NOTHING,
        [snapshot],
    );
    const ageMs = useCallback(
        (id: number): number | null => {
            const ts = snapshot.devices[id]?.reading?.ts_ms;

            return ts === undefined ? null : Math.max(0, now - ts);
        },
        [snapshot, now],
    );
    const isStale = useCallback(
        (id: number): boolean => {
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
        ageMs,
        isStale,
    };
}
