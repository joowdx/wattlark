import { useState } from 'react';
import type { ComponentProps, ReactNode, SubmitEvent } from 'react';
import type {
    Account,
    Attendant,
    CatalogueItem,
    FoundMeter,
    Labels,
    Machine,
    MeterChannel,
    MeterRow,
    PaymentMethodRow,
    PhoneRow,
    QueueInUse,
    SharedProps,
} from '@/types';

// What the tests of the Setup pages share: a stand-in for Inertia, and rows as the server sends them.

/** What `usePage` gives; a test sets it before it draws a page. */
export const page = {
    url: '/',
    props: {} as Partial<SharedProps> & Shared,
    flash: {},
};
type Shared = { errors?: Record<string, string> };

type Refused = Record<string, string>;

/** The form sent last, where to, and the server's answer to it. */
export const server = {
    to: '',
    sent: {} as Record<string, unknown>,
    refuse: (() => {}) as (errors: Refused) => void,
    save: (() => {}) as (flash: object) => void,
    /** The network fails: nothing is known of what was sent. */
    lose: () => {},
};

type FormState = {
    errors: Refused;
    processing: boolean;
    setError: (field: string, message: string) => void;
    clearErrors: (field: string) => void;
};

function Form({
    action,
    children,
    transform = (data) => data,
    onBefore,
    onSuccess,
    onError,
    onNetworkError,
    onFinish,
}: {
    action?: string;
    children: (form: FormState) => ReactNode;
    transform?: (data: Record<string, unknown>) => Record<string, unknown>;
    onBefore?: () => boolean | void;
    onSuccess?: (page: { flash: object }) => void;
    onError?: (errors: Refused) => void;
    onNetworkError?: () => void;
    onFinish?: () => void;
}) {
    const [errors, setErrors] = useState<Refused>({});
    const send = (e: SubmitEvent<HTMLFormElement>) => {
        e.preventDefault();

        if (onBefore?.() === false) {
            return;
        }

        server.to = action ?? '';
        server.sent = transform(
            Object.fromEntries(new FormData(e.currentTarget)),
        );
        server.refuse = (refused) => {
            setErrors(refused);
            onError?.(refused);
            onFinish?.();
        };
        server.save = (flash) => {
            onSuccess?.({ flash });
            onFinish?.();
        };
        server.lose = () => {
            onNetworkError?.();
            onFinish?.();
        };
    };

    return (
        <form onSubmit={send}>
            {children({
                errors,
                processing: false,
                setError: (field, message) =>
                    setErrors((now) => ({ ...now, [field]: message })),
                clearErrors: (field) =>
                    setErrors((now) =>
                        Object.fromEntries(
                            Object.entries(now).filter(([f]) => f !== field),
                        ),
                    ),
            })}
        </form>
    );
}

type Visit = {
    onStart?: () => void;
    onSuccess?: (page: { flash: object }) => void;
    onError?: (errors: Refused) => void;
    onFinish?: () => void;
};

/** A visit without a form; it is under way until the server answers. */
function post(url: string, data: Record<string, unknown>, visit: Visit = {}) {
    server.to = url;
    server.sent = data;
    server.refuse = (refused) => {
        visit.onError?.(refused);
        visit.onFinish?.();
    };
    server.save = (flash) => {
        visit.onSuccess?.({ flash });
        visit.onFinish?.();
    };
    visit.onStart?.();
}

export const inertia = {
    Form,
    Head: () => null,
    Link: ({ children, ...link }: ComponentProps<'a'>) => (
        <a {...link}>{children}</a>
    ),
    router: {
        post,
        patch: post,
        put: post,
        delete: (url: string, visit?: Visit) => post(url, {}, visit),
        reload: () => {},
        replace: ({ url }: { url: string }) =>
            history.replaceState(null, '', url),
    },
    usePage: () => page,
};

export function inShop(name = 'Main', currency = 'PHP') {
    page.props = {
        currentShop: {
            id: 'shop-1',
            name,
            time_zone: 'Asia/Manila',
            icon: null,
            gap_threshold_s: 10,
            currency,
        },
        errors: {},
        labels: {
            causes: {},
            kinds: {},
            states: {},
            account_status: { ok: 'OK', needs_password: 'Needs a password' },
            machine_kinds: { washer: 'Washer', dryer: 'Dryer' },
            cycles: {},
            statuses: {},
            photos: {} as Labels['photos'],
        },
    };
}

/** jsdom has no media queries: every one of a wide window's holds. */
export const wideWindow = (media: string) => ({
    media,
    matches: true,
    addEventListener: () => {},
    removeEventListener: () => {},
});

export const machine = (more: Partial<Machine> = {}): Machine => ({
    id: 'm1',
    shop_id: 'shop-1',
    name: 'Washer 1',
    kind: 'washer',
    active: true,
    channel_id: 'c1',
    profile_id: 'p1',
    ...more,
});

/** The kind of a meter in a socket. Rust reads this file for the old name of a meter (022 AS1-1). */
export const IN_SOCKET = 'smart plug'.slice('smart '.length);

export const channel = (more: Partial<MeterChannel> = {}): MeterChannel => ({
    id: 'c1',
    number: 1,
    machine_id: null,
    reversed: false,
    last_reading: null,
    ...more,
});

export const meter = (more: Partial<MeterRow> = {}): MeterRow => ({
    id: 'd1',
    mac: 'AA:BB:CC:DD:EE:01',
    ip: '192.168.1.21',
    maker: 'Tapo',
    model: 'P110M',
    kind: IN_SOCKET,
    name: null,
    app: 'the Tapo app',
    has_switch: true,
    enabled: true,
    state: 'recording',
    word: 'Recording',
    sign_in: 'account',
    account_id: 'a1',
    password_set_ms: 1_700_000_000_000,
    password_needed: false,
    open: false,
    channels: [channel()],
    ...more,
});

export const account = (more: Partial<Account> = {}): Account => ({
    id: 'a1',
    maker: 'Tapo',
    username: 'liza@example.com',
    ...more,
});

export const found = (more: Partial<FoundMeter> = {}): FoundMeter => ({
    mac: 'AA:BB:CC:DD:EE:01',
    ip: '192.168.1.21',
    driver: 'tapo',
    maker: 'Tapo',
    model: 'P110M',
    kind: IN_SOCKET,
    name: null,
    app: 'the Tapo app',
    support: 'supported',
    tried: true,
    sign_in: 'account',
    channels: 1,
    registered: null,
    ...more,
});

export const item = (more: Partial<CatalogueItem> = {}): CatalogueItem => ({
    id: 'i1',
    name: 'Wash',
    kind: 'washer',
    asks_photo: 'no',
    asks_name: 'optional',
    queue_id: null,
    icon: null,
    colour: null,
    active: true,
    price: { minor: 6_000, text: '₱60.00' },
    price_from_ms: 1_700_000_000_000,
    unit: null,
    on_hand: null,
    low_stock: null,
    low: false,
    ...more,
});

export const queue = (more: Partial<QueueInUse> = {}): QueueInUse => ({
    id: 'q1',
    name: 'Services',
    steps: queueSteps('To do', 'In progress'),
    services: [],
    orders: 0,
    step_orders: {},
    ...more,
});

/** Steps with these names in this order; their ids are the names. */
export const queueSteps = (...names: string[]) =>
    names.map((name, place) => ({
        id: name,
        name,
        place,
        created_ms: 0,
        removed_ms: null,
        before_id: null,
    }));

export const method = (
    more: Partial<PaymentMethodRow> = {},
): PaymentMethodRow => ({
    id: 'gcash',
    name: 'GCash',
    active: true,
    asks_reference: true,
    number: '0917 555 0123',
    can_delete: false,
    code: null,
    ...more,
});

export const attendant = (more: Partial<Attendant> = {}): Attendant => ({
    id: 'u1',
    username: 'ana',
    enabled: true,
    open_shift: false,
    created_ms: 1_700_000_000_000,
    ...more,
});

export const phone = (more: Partial<PhoneRow> = {}): PhoneRow => ({
    id: 't1',
    name: 'Counter tablet',
    enrolled_ms: 1_700_000_000_000,
    last_seen_ms: null,
    app_name: null,
    update_ready: false,
    revoked_ms: null,
    missing: [],
    online: false,
    waiting: 0,
    offline: [],
    uncertain: 0,
    ...more,
});

/** `count` rows, each with an id of its own. */
export const many = <T,>(count: number, row: (more: { id: string }) => T) =>
    Array.from({ length: count }, (_, i) => row({ id: `row-${i}` }));
