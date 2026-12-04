// Shared props of every page (contracts/ui-pages.md "Shared props"), set by
// src/http/middleware/handle_inertia_requests.rs.

export type Owner = {
    id: number;
    username: string;
    role: string;
};

export type ShopSummary = {
    id: number;
    name: string;
    time_zone: string;
};

export type CurrentShop = ShopSummary & {
    gap_threshold_s: number;
};

export type BannerKind = 'audit_broken' | 'storage_low' | 'needs_password';

export type Banner = {
    kind: BannerKind;
    text: string;
    href?: string;
};

/** What a redirect flashes for the next page only (`usePage().flash`). */
export type Flash = {
    success?: string;
    error?: string;
    verify?: VerifyResult;
};

/** The result of re-walking the change history (`POST /system/verify`). */
export type VerifyResult = {
    ok: boolean;
    entries: number | null;
    first_bad_seq: number | null;
};

/** Plain-word texts for codes (005 FR-011), from src/http/resources/labels.rs. */
export type Labels = {
    causes: Record<string, string>;
    kinds: Record<string, string>;
    states: Record<string, string>;
    account_status: Record<string, string>;
    machine_kinds: Record<string, string>;
};

export type SharedProps = {
    owner: Owner | null;
    shops: ShopSummary[];
    currentShop: CurrentShop | null;
    banners: Banner[];
    labels: Labels;
};

// Records as the owner screens get them (src/http/resources).

export type Account = {
    id: number;
    shop_id: number;
    vendor: string;
    username: string;
    status: string;
    password_set_ms: number | null;
};

export type Machine = {
    id: number;
    shop_id: number;
    name: string;
    kind: string;
    active: boolean;
    device_id: number | null;
};

/** `Error` keys of a refused form: field messages, `_form` and `_code` (WebError). */
export type FormErrors = Record<string, string | undefined>;
