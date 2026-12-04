// Shared props of every page (contracts/ui-pages.md "Shared props"), set by
// app/Http/Middleware/HandleInertiaRequests.php.

export type Owner = {
    id: number;
    login: string;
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

export type Flash = {
    success?: string | null;
    error?: string | null;
};

/** Plain-word texts for codes (005 FR-011), from app/Support/Labels.php. */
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
    flash: Flash;
    labels: Labels;
};

// Records as the owner screens get them (app/Http/Present.php).

export type Account = {
    id: number;
    shop_id: number;
    vendor: string;
    login: string;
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
