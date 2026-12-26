import {
    createContext,
    createElement,
    useCallback,
    useContext,
    useEffect,
    useMemo,
    useState,
    useSyncExternalStore,
} from 'react';
import type { ReactNode } from 'react';
import { refresh } from '@/lib/refresh';
import { shopLiveFeeds } from '@/lib/routes';
import { useNow } from '@/hooks/useNow';
import type { Cycle, MachineStatus } from '@/types';

// Live values of a shop's machines (research R21) from `GET /shops/{id}/live`. This file is the
// only client of that stream: the frame opens it once with `LiveShopProvider`, and the side
// list, the bottom bar and the page all read from it (011 R6).

/**
 * A `state` event: `recording`, `gap`, `relay_off` or `disabled` since `since_ms`, with the
 * machine's status as the server derived it (spec 009; absent for a channel on no machine).
 */
export type LiveState = {
    channel_id?: string;
    gap_cause: string | null;
    machine_id?: string | null;
    meter_id?: string;
    since_ms: number;
    state: string;
    status?: MachineStatus;
};

/** A `reading` event; the page props seed only `ts_ms` and `power_w`. */
export type LiveReading = {
    current_a?: number | null;
    channel_id?: string;
    machine_id?: string | null;
    meter_id?: string;
    power_w: number;
    relay_on?: boolean | null;
    ts_ms: number;
    voltage_v?: number | null;
};

export type ChannelLive = {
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
    channel_id: string;
    machine_id: string;
    meter_id: string;
};

/** What the stream said about a channel; `state_at` is this browser's clock when it did. */
type StreamedChannel = ChannelLive & { state_at?: number };
type StreamedMachine = MachineLive & { at: number };

type Snapshot = {
    connected: boolean;
    channels: Readonly<Record<string, StreamedChannel>>;
    machines: Readonly<Record<string, StreamedMachine>>;
};

/** What the server's props say, for the components that show it. */
type Seeds = {
    channels: Record<string, ChannelLive>;
    machines: Record<string, MachineLive>;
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

/** Props this much newer than what was streamed are believed instead of it. */
const PROPS_WIN_MS = 5000;

const NOTHING: ChannelLive = Object.freeze({});
const NO_CYCLE: MachineLive = Object.freeze({ cycle: null, cycles_today: 0 });

function createLiveStore(url: string) {
    let snapshot: Snapshot = { connected: true, channels: {}, machines: {} };
    // Only to tell what an event changed; the components show their seeds themselves.
    const seeds: Seeds = { channels: {}, machines: {} };
    const listeners = new Set<() => void>();
    const queueListeners = new Set<() => void>();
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

    const queueChanged = () => queueListeners.forEach((l) => l());

    const merge = (ev: Event, key: 'state' | 'reading') => {
        let data: (LiveState & LiveReading) | null = null;

        try {
            data = JSON.parse((ev as MessageEvent<string>).data);
        } catch {
            return;
        }

        if (!data || typeof data.channel_id !== 'string') {
            return;
        }

        const id = data.channel_id;
        const before = (
            snapshot.channels[id]?.state ?? seeds.channels[id]?.state
        )?.status;
        emit({
            ...snapshot,
            channels: {
                ...snapshot.channels,
                [id]: {
                    ...snapshot.channels[id],
                    [key]: data,
                    ...(key === 'state' && { state_at: Date.now() }),
                },
            },
        });

        // The shop notice for a server-side outage is a banner the server builds (009 R6).
        if (key === 'state' && crossesNoReading(before, data.status)) {
            refresh(['banners']);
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
                [id]: {
                    ...applyCycle(
                        snapshot.machines[id] ?? seeds.machines[id],
                        data,
                    ),
                    at: Date.now(),
                },
            },
        });
    };

    const connect = () => {
        timer = null;

        if (!running || typeof EventSource === 'undefined') {
            return;
        }

        const es = new EventSource(url);
        source = es;
        es.addEventListener('open', () => {
            // What changed in the queue while the stream was down was not told.
            if (!snapshot.connected) {
                queueChanged();
            }

            setConnected(true);
        });
        es.addEventListener('error', () => {
            if (source !== es) {
                return;
            }

            setConnected(false);

            // CONNECTING: the browser retries by itself. CLOSED: it gave up, so reopen here;
            // every (re)connect starts with each channel's state, so the page catches up.
            if (es.readyState === EventSource.CLOSED) {
                es.close();
                source = null;
                timer = setTimeout(connect, RECONNECT_MS);
            }
        });
        es.addEventListener('state', (ev) => merge(ev, 'state'));
        es.addEventListener('reading', (ev) => merge(ev, 'reading'));
        es.addEventListener('cycle', mergeCycle);
        es.addEventListener('queue', queueChanged);
    };

    return {
        subscribe(listener: () => void) {
            listeners.add(listener);

            return () => {
                listeners.delete(listener);
            };
        },
        onQueue(listener: () => void) {
            queueListeners.add(listener);

            return () => {
                queueListeners.delete(listener);
            };
        },
        getSnapshot: () => snapshot,
        seed(channels: Seeds['channels'], machines: Seeds['machines']) {
            Object.assign(seeds.channels, channels);
            Object.assign(seeds.machines, machines);
        },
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
    /** Values by channel from the page props, shown before the stream says anything. */
    initial?: Record<string, ChannelLive>;
    /** Per-machine open cycle and today's count from the page props. */
    initialMachines?: Record<string, MachineLive>;
};

type LiveStore = ReturnType<typeof createLiveStore>;

const LiveShopContext = createContext<{
    shopId: string;
    store: LiveStore;
} | null>(null);

function useRunning(store: LiveStore | null) {
    useEffect(() => {
        store?.start();

        return () => store?.stop();
    }, [store]);
}

/** One live connection for everything inside, however many pages come and go. */
export function LiveShopProvider({
    shopId,
    children,
}: {
    shopId: string;
    children?: ReactNode;
}) {
    const live = useMemo(
        () => ({
            shopId,
            store: createLiveStore(shopLiveFeeds.show.url(shopId)),
        }),
        [shopId],
    );
    useRunning(live.store);

    return createElement(LiveShopContext, { value: live }, children);
}

const NO_STORE = {
    subscribe: () => () => {},
    connected: () => true,
};

/** Whether the surrounding provider's stream is up; true where there is none. */
export function useLiveConnected(): boolean {
    const store = useContext(LiveShopContext)?.store;

    return useSyncExternalStore(
        store?.subscribe ?? NO_STORE.subscribe,
        store ? () => store.getSnapshot().connected : NO_STORE.connected,
    );
}

/** Asks for these props again whenever the shop's queue changes (014 research R16). */
export function useQueueNews(only: string[]): void {
    const store = useContext(LiveShopContext)?.store;
    const props = only.join();

    useEffect(
        () => store?.onQueue(() => refresh(props.split(','))),
        [store, props],
    );
}

export function useLiveShop(
    shopId: string,
    { serverNowMs, thresholdMs, initial, initialMachines }: LiveShopOptions,
) {
    const shared = useContext(LiveShopContext);
    const outer = shared?.shopId === shopId ? shared.store : null;
    const own = useMemo(
        () => (outer ? null : createLiveStore(shopLiveFeeds.show.url(shopId))),
        [outer, shopId],
    );
    const store = (outer ?? own)!;
    useRunning(own);

    useEffect(() => {
        store.seed(initial ?? {}, initialMachines ?? {});
    }, [store, initial, initialMachines]);

    const snapshot = useSyncExternalStore(
        store.subscribe,
        store.getSnapshot,
        store.getSnapshot,
    );
    const now = useNow(serverNowMs);
    // The server's clock against this browser's, as the first props told it.
    const [offset] = useState(() => serverNowMs - Date.now());

    const believesProps = useCallback(
        (streamedAt: number) =>
            serverNowMs > streamedAt + offset + PROPS_WIN_MS,
        [serverNowMs, offset],
    );

    const channel = useCallback(
        (id: string): ChannelLive => {
            const seed = initial?.[id];
            const streamed = snapshot.channels[id];

            if (!streamed) {
                return seed ?? NOTHING;
            }

            const older =
                seed?.state !== undefined &&
                believesProps(streamed.state_at ?? -Infinity);
            const behind =
                seed?.reading !== undefined &&
                seed.reading.ts_ms > (streamed.reading?.ts_ms ?? -Infinity);

            return {
                state: older ? seed.state : (streamed.state ?? seed?.state),
                reading: behind ? seed.reading : streamed.reading,
            };
        },
        [snapshot, initial, believesProps],
    );
    const machine = useCallback(
        (id: string): MachineLive => {
            const seed = initialMachines?.[id];
            const streamed = snapshot.machines[id];

            if (!streamed || (seed && believesProps(streamed.at))) {
                return seed ?? NO_CYCLE;
            }

            return streamed;
        },
        [snapshot, initialMachines, believesProps],
    );
    const ageMs = useCallback(
        (id: string): number | null => {
            const ts = channel(id).reading?.ts_ms;

            return ts === undefined ? null : Math.max(0, now - ts);
        },
        [channel, now],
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
        now,
        channel,
        machine,
        ageMs,
        isStale,
    };
}
