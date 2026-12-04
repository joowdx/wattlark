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
};

export type SharedProps = {
    owner: Owner | null;
    shops: ShopSummary[];
    currentShop: CurrentShop | null;
    banners: Banner[];
    flash: Flash;
    labels: Labels;
};
