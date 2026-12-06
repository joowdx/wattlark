import { act, render, renderHook, screen } from '@testing-library/react';
import { createElement } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import ConnectionBanner from '@/components/ConnectionBanner';
import { useLiveShop } from '@/hooks/useLiveShop';

const reload = vi.hoisted(() => vi.fn());
vi.mock('@inertiajs/react', () => ({ router: { reload } }));

// research R21: per-device state from the `state` and `reading` events (compat §9), ages
// against the server clock, a banner while disconnected, and a reconnect 3 s after CLOSED.

type Listener = (ev: MessageEvent | Event) => void;

class FakeEventSource {
    static readonly CONNECTING = 0;
    static readonly OPEN = 1;
    static readonly CLOSED = 2;
    static all: FakeEventSource[] = [];

    readonly url: string;
    readyState = FakeEventSource.CONNECTING;
    closed = false;
    private listeners = new Map<string, Listener[]>();

    constructor(url: string) {
        this.url = url;
        FakeEventSource.all.push(this);
    }

    static last(): FakeEventSource {
        return FakeEventSource.all[FakeEventSource.all.length - 1];
    }

    addEventListener(type: string, fn: Listener) {
        this.listeners.set(type, [...(this.listeners.get(type) ?? []), fn]);
    }

    removeEventListener(type: string, fn: Listener) {
        this.listeners.set(
            type,
            (this.listeners.get(type) ?? []).filter((l) => l !== fn),
        );
    }

    close() {
        this.closed = true;
        this.readyState = FakeEventSource.CLOSED;
    }

    open() {
        this.readyState = FakeEventSource.OPEN;
        this.fire('open', new Event('open'));
    }

    send(type: 'state' | 'reading', data: object) {
        this.fire(type, new MessageEvent(type, { data: JSON.stringify(data) }));
    }

    /** The browser retries by itself (CONNECTING) or gives up (CLOSED). */
    fail(readyState: number) {
        this.readyState = readyState;
        this.fire('error', new Event('error'));
    }

    private fire(type: string, ev: Event) {
        for (const fn of this.listeners.get(type) ?? []) {
            fn(ev as MessageEvent);
        }
    }
}

const SERVER_NOW = 1_768_435_200_000;
const CLIENT_NOW = SERVER_NOW - 7_000; // the browser's clock is 7 s behind the server's

function reading(device: string, ts: number, watts = 812.5) {
    return {
        current_a: 3.5,
        device_id: device,
        machine_id: `1${device}`,
        power_w: watts,
        relay_on: true,
        ts_ms: ts,
        voltage_v: 231.2,
    };
}

function state(device: string, s: string, cause: string | null = null) {
    return {
        device_id: device,
        gap_cause: cause,
        machine_id: `1${device}`,
        since_ms: SERVER_NOW - 60_000,
        state: s,
    };
}

function mount(thresholdMs = 10_000) {
    return renderHook(() =>
        useLiveShop('4', { serverNowMs: SERVER_NOW, thresholdMs }),
    );
}

beforeEach(() => {
    reload.mockClear();
    FakeEventSource.all = [];
    vi.useFakeTimers({ now: CLIENT_NOW });
    vi.stubGlobal('EventSource', FakeEventSource);
});

afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
});

describe('useLiveShop', () => {
    it('opens the shop stream and keeps state per device', () => {
        const { result } = mount();
        expect(FakeEventSource.all).toHaveLength(1);
        expect(FakeEventSource.last().url).toBe('/shops/4/live');

        act(() => {
            const es = FakeEventSource.last();
            es.open();
            es.send('state', state('1', 'recording'));
            es.send('state', state('2', 'gap', 'plug_unreachable'));
            es.send('reading', reading('1', SERVER_NOW - 1_000));
        });

        const one = result.current.device('1');
        expect(one.state?.state).toBe('recording');
        expect(one.reading?.power_w).toBe(812.5);
        expect(one.reading?.voltage_v).toBe(231.2);
        const two = result.current.device('2');
        expect(two.state?.state).toBe('gap');
        expect(two.state?.gap_cause).toBe('plug_unreachable');
        expect(two.reading).toBeUndefined();
        expect(result.current.device('3')).toEqual({});

        act(() => {
            FakeEventSource.last().send(
                'reading',
                reading('1', SERVER_NOW, 0.4),
            );
        });
        expect(result.current.device('1').reading?.power_w).toBe(0.4);
        expect(result.current.device('1').state?.state).toBe('recording');
    });

    it('starts from the page props before the stream says anything', () => {
        const { result } = renderHook(() =>
            useLiveShop('4', {
                serverNowMs: SERVER_NOW,
                thresholdMs: 10_000,
                initial: {
                    7: { reading: { ts_ms: SERVER_NOW - 2_000, power_w: 5 } },
                },
            }),
        );
        expect(result.current.device('7').reading?.power_w).toBe(5);
        expect(result.current.ageMs('7')).toBe(2_000);
    });

    it('measures ages against the server clock and marks old readings stale', () => {
        const { result } = mount(10_000);
        act(() => {
            FakeEventSource.last().open();
            FakeEventSource.last().send(
                'reading',
                reading('1', SERVER_NOW - 4_000),
            );
        });
        // Measured with the browser's own clock it would be -3 s; the server offset makes it 4 s.
        expect(result.current.ageMs('1')).toBe(4_000);
        expect(result.current.isStale('1')).toBe(false);
        expect(result.current.ageMs('2')).toBeNull();
        expect(result.current.isStale('2')).toBe(false);

        // The 1 s ticker moves the age on without any new event.
        act(() => {
            vi.advanceTimersByTime(6_000);
        });
        expect(result.current.ageMs('1')).toBe(10_000);
        expect(result.current.isStale('1')).toBe(false);
        act(() => {
            vi.advanceTimersByTime(1_000);
        });
        expect(result.current.ageMs('1')).toBe(11_000);
        expect(result.current.isStale('1')).toBe(true);

        // A fresh reading is live again.
        act(() => {
            FakeEventSource.last().send(
                'reading',
                reading('1', SERVER_NOW + 7_000),
            );
        });
        expect(result.current.isStale('1')).toBe(false);
    });

    it('reconnects 3 s after the browser gives up, and not while it retries', () => {
        const { result } = mount();
        const first = FakeEventSource.last();
        act(() => first.open());
        expect(result.current.connected).toBe(true);

        // CONNECTING: the browser retries by itself; no second connection.
        act(() => first.fail(FakeEventSource.CONNECTING));
        expect(result.current.connected).toBe(false);
        act(() => {
            vi.advanceTimersByTime(10_000);
        });
        expect(FakeEventSource.all).toHaveLength(1);
        act(() => first.open());
        expect(result.current.connected).toBe(true);

        // CLOSED: reopened by the hook after 3 s, not before.
        act(() => first.fail(FakeEventSource.CLOSED));
        expect(result.current.connected).toBe(false);
        act(() => {
            vi.advanceTimersByTime(2_999);
        });
        expect(FakeEventSource.all).toHaveLength(1);
        act(() => {
            vi.advanceTimersByTime(1);
        });
        expect(FakeEventSource.all).toHaveLength(2);
        const second = FakeEventSource.last();
        expect(second.url).toBe('/shops/4/live');

        // The new connection starts with every device's state, so the page catches up.
        act(() => {
            second.open();
            second.send('state', state('1', 'relay_off'));
        });
        expect(result.current.connected).toBe(true);
        expect(result.current.device('1').state?.state).toBe('relay_off');
    });

    it('closes the stream and stops reconnecting on unmount', () => {
        const { unmount } = mount();
        const es = FakeEventSource.last();
        act(() => es.fail(FakeEventSource.CLOSED));
        unmount();
        expect(es.closed).toBe(true);
        act(() => {
            vi.advanceTimersByTime(10_000);
        });
        expect(FakeEventSource.all).toHaveLength(1);
    });

    it('ignores events it cannot read', () => {
        const { result } = mount();
        act(() => {
            const es = FakeEventSource.last();
            es.open();
            (es as unknown as { fire: (t: string, e: Event) => void }).fire(
                'reading',
                new MessageEvent('reading', { data: 'not json' }),
            );
        });
        expect(result.current.device('1')).toEqual({});
    });
});

describe('ConnectionBanner', () => {
    it('is a polite live region that speaks only while disconnected', () => {
        const { rerender } = render(
            createElement(ConnectionBanner, { connected: true }),
        );
        const region = screen.getByRole('status');
        expect(region.getAttribute('aria-live')).toBe('polite');
        expect(region.textContent).toBe('');

        rerender(createElement(ConnectionBanner, { connected: false }));
        expect(screen.getByRole('status').textContent).toBe(
            'Disconnected from the server — reconnecting…',
        );

        rerender(createElement(ConnectionBanner, { connected: true }));
        expect(screen.getByRole('status').textContent).toBe('');
    });
});

describe('the shop notice (009 R6)', () => {
    function status(device: string, code: string) {
        return {
            ...state(device, code === 'no_reading' ? 'gap' : 'recording'),
            status: { code, since_ms: SERVER_NOW - 60_000 },
        };
    }

    it('reloads banners when a status enters or leaves No reading, and only then', () => {
        mount();
        const es = FakeEventSource.last();
        act(() => {
            es.open();
            es.send('state', status('a', 'idle'));
            es.send('state', status('b', 'idle'));
        });
        expect(reload).not.toHaveBeenCalled();

        act(() => es.send('state', status('a', 'no_reading')));
        expect(reload).toHaveBeenCalledTimes(1);
        expect(reload).toHaveBeenLastCalledWith({ only: ['banners'] });

        act(() => {
            es.send('state', status('a', 'no_reading'));
            es.send('state', status('b', 'running'));
        });
        expect(reload).toHaveBeenCalledTimes(1);

        act(() => es.send('state', status('a', 'connecting')));
        expect(reload).toHaveBeenCalledTimes(2);
    });
});
