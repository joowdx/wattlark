import { useState } from 'react';
import type { ComponentProps, ReactNode, SubmitEvent } from 'react';
import type {
    Account,
    Attendant,
    CatalogueItem,
    Labels,
    Machine,
    PaymentMethodRow,
    PhoneRow,
    SharedProps,
} from '@/types';

// What the tests of the Setup pages share: a stand-in for Inertia, and rows as the server sends them.

/** What `usePage` gives; a test sets it before it draws a page. */
export const page = { props: {} as Partial<SharedProps> & Shared, flash: {} };
type Shared = { errors?: Record<string, string> };

type Refused = Record<string, string>;

/** The form sent last, and the server's answer to it. */
export const server = {
    sent: {} as Record<string, unknown>,
    refuse: (() => {}) as (errors: Refused) => void,
    save: (() => {}) as (flash: object) => void,
};

type FormState = {
    errors: Refused;
    processing: boolean;
    setError: (field: string, message: string) => void;
    clearErrors: (field: string) => void;
};

function Form({
    children,
    transform = (data) => data,
    onSuccess,
    onError,
}: {
    children: (form: FormState) => ReactNode;
    transform?: (data: Record<string, unknown>) => Record<string, unknown>;
    onSuccess?: (page: { flash: object }) => void;
    onError?: (errors: Refused) => void;
}) {
    const [errors, setErrors] = useState<Refused>({});
    const send = (e: SubmitEvent<HTMLFormElement>) => {
        e.preventDefault();
        server.sent = transform(
            Object.fromEntries(new FormData(e.currentTarget)),
        );
        server.refuse = (refused) => {
            setErrors(refused);
            onError?.(refused);
        };
        server.save = (flash) => onSuccess?.({ flash });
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

export const inertia = {
    Form,
    Head: () => null,
    Link: ({ children, ...link }: ComponentProps<'a'>) => (
        <a {...link}>{children}</a>
    ),
    router: {},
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

export const meter = (more: object = {}) => ({
    id: 'd1',
    channel_id: 'c1',
    mac: 'AA:BB:CC:DD:EE:01',
    ip: '192.168.1.21',
    driver: 'tapo',
    model: 'P110M',
    account_id: 'a1',
    machine_id: null,
    enabled: true,
    state: 'recording',
    word: 'Recording',
    ...more,
});

export const account = (more: Partial<Account> = {}): Account => ({
    id: 'a1',
    shop_id: 'shop-1',
    vendor: 'tplink',
    username: 'liza@example.com',
    status: 'ok',
    password_set_ms: 1_700_000_000_000,
    ...more,
});

export const item = (more: Partial<CatalogueItem> = {}): CatalogueItem => ({
    id: 'i1',
    name: 'Wash',
    kind: 'washer',
    asks_photo: 'no',
    asks_name: 'optional',
    tracked: false,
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
    app_version: null,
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
