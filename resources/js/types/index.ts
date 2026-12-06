// Shared props of every page (contracts/ui-pages.md "Shared props"), set by
// src/http/middleware/handle_inertia_requests.rs.

export type Owner = {
    id: string;
    username: string;
    role: string;
};

export type ShopSummary = {
    id: string;
    name: string;
    time_zone: string;
};

export type CurrentShop = ShopSummary & {
    gap_threshold_s: number;
    /** ISO 4217 code amounts are shown in (spec 003). */
    currency: string;
};

export type Role = 'owner' | 'attendant';

export type BannerKind =
    'audit_broken' | 'storage_low' | 'needs_password' | 'server_network';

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
    first_bad_id: string | null;
    /** A stored record with no history entry (a sale line added straight into the file). */
    unrecorded: { what: string; id: string } | null;
};

/** Plain-word texts for codes (005 FR-011), from src/http/resources/labels.rs. */
export type Labels = {
    causes: Record<string, string>;
    kinds: Record<string, string>;
    states: Record<string, string>;
    account_status: Record<string, string>;
    machine_kinds: Record<string, string>;
    /** Cycle statuses, incomplete reasons and flags (spec 002 FR-016). */
    cycles: Record<string, string>;
    /** A machine's one status (spec 009). */
    statuses: Record<string, string>;
};

export type SharedProps = {
    /** The signed-in user's role; an attendant reaches only the counter (spec 003). */
    role: Role | null;
    owner: Owner | null;
    shops: ShopSummary[];
    currentShop: CurrentShop | null;
    banners: Banner[];
    labels: Labels;
};

// Records as the owner screens get them (src/http/resources).

export type Account = {
    id: string;
    shop_id: string;
    vendor: string;
    username: string;
    status: string;
    password_set_ms: number | null;
};

/** An amount and its words in the shop's currency (spec 003); React never adds amounts. */
export type Money = { minor: number; text: string };

export type ItemKind = 'washer' | 'dryer' | 'other';

export type Attendant = {
    id: string;
    username: string;
    enabled: boolean;
    open_shift: boolean;
    created_ms: number;
};

export type CatalogueItem = {
    id: string;
    name: string;
    kind: ItemKind;
    active: boolean;
    price: Money;
    price_from_ms: number;
};

export type Machine = {
    id: string;
    shop_id: string;
    name: string;
    kind: string;
    active: boolean;
    device_id: string | null;
    profile_id: string;
};

/** An appliance profile a machine can be detected by (spec 002 US5). */
export type ProfileOption = {
    id: string;
    key: string;
    version: number;
    kind: string;
    name: string;
    validated: boolean;
};

/** `Error` keys of a refused form: field messages, `_form` and `_code` (WebError). */
export type FormErrors = Record<string, string | undefined>;

// Cycles (spec 002 contracts/ui-props.md), from src/http/resources/cycles.rs.

export type CycleStatus = 'in_progress' | 'complete' | 'incomplete';

export type IncompleteReason =
    'start_in_gap' | 'end_in_gap' | 'stopped_midway' | 'plug_changed';

export type CycleGap = {
    event_id: string;
    cause: string | null;
    started_ms: number;
    ended_ms: number | null;
};

/** A machine's one status, derived by the server (spec 009 contracts/machine-status.md). */
export type MachineStatus = {
    code: string;
    since_ms: number;
    cause?: string;
    cycle?: Pick<
        Cycle,
        | 'status'
        | 'incomplete_reason'
        | 'spans_gap'
        | 'boundary_uncertain'
        | 'profile_not_validated'
    >;
    next?: { text: string; href: string };
};

export type Cycle = {
    id: string;
    started_ms: number;
    /** `null` while in progress. */
    ended_ms: number | null;
    status: CycleStatus;
    incomplete_reason: IncompleteReason | null;
    spans_gap: boolean;
    boundary_uncertain: boolean;
    profile_not_validated: boolean;
    energy_wh: number | null;
    peak_w: number | null;
    gaps: CycleGap[];
    profile: { key: string; version: number; name: string };
};

export type HistoryItem =
    | { type: 'cycle'; cycle: Cycle }
    | {
          type: 'gap';
          event_id: string;
          cause: string | null;
          started_ms: number;
          ended_ms: number | null;
      }
    | {
          type: 'unrecognised';
          started_ms: number;
          ended_ms: number;
          energy_wh: number;
          peak_w: number;
      };

export type HistoryDay = {
    /** YYYY-MM-DD in the shop's time zone. */
    date: string;
    /** Cycles started that day. */
    count: number;
    /** Newest first. */
    items: HistoryItem[];
};

export type CycleHistory = {
    days: HistoryDay[];
    /** Pass as `?before=` for the older days. */
    before: string | null;
};
