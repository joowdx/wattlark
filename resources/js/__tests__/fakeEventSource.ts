/** A browser's EventSource whose events the test sends (research R21). */
type Listener = (ev: MessageEvent | Event) => void;

export class FakeEventSource {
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

    send(type: 'state' | 'reading' | 'cycle' | 'queue', data: object) {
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
