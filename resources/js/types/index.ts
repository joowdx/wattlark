import type { PhotoChange } from './held';

// Shared props of every page (contracts/ui-pages.md "Shared props"), set by
// src/http/middleware/handle_inertia_requests.rs.

export type Owner = {
    id: string;
    username: string;
    role: string;
};

/** The shop's own picture, and what stands behind it (020). */
export type ShopIcon = {
    url: string;
    background: 'white' | 'black' | 'transparent';
};

export type ShopSummary = {
    id: string;
    name: string;
    time_zone: string;
    /** Null: Wattlark's mark stands in its place. */
    icon: ShopIcon | null;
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
    /** A one-time phone enrolment code, shown once (010 AS7-1). */
    enrolment?: EnrolmentShown;
    /** What the picture of a payment code says (015 US1). */
    reading?: CodeReading;
    /** The method that just got a code, to be tried next (015 US3). */
    try_code?: string;
    /** The order that the sale just made (014 AS1-2). */
    order?: OrderMade;
    /** The step just marked on an order (014 US2). */
    step?: MarkedStep;
    /** What the scan just made found (022 US2). */
    scan?: ScanResult;
};

/** What a scan of the shop's network, or one address of it, found (022 contracts/http.md). */
export type ScanResult = { found: FoundMeter[] };

/** What a meter needs to be read. */
export type SignIn = 'account' | 'password' | 'none';

export type FoundMeter = {
    mac: string;
    ip: string;
    /** Sent back only; never shown. */
    driver: string;
    maker: string;
    /** Null: it is told only after signing in. */
    model: string | null;
    kind: string;
    /** The name it has in its maker's app. */
    name: string | null;
    /** That app, as the maker calls it: "the … app". */
    app: string;
    support: 'supported' | 'not_yet' | 'unknown';
    /** Whether this model was ever read for real. */
    tried: boolean;
    sign_in: SignIn;
    /** Null: not known before the model is. */
    channels: number | null;
    registered:
        null | { meter_id: string; machines: string[] } | { other_shop: true };
};

/** A model that the server can read. */
export type SupportedMeter = { maker: string; model: string; tried: boolean };

export type OrderRef = { id: string; number: number };

export type OrderMade = OrderRef & { name: string | null };

export type MarkedStep = {
    order: string;
    text: string;
    /** What an undo takes back; null when there is nothing to take back. */
    undoes: string | null;
    released: boolean;
};

export type EnrolmentShown = {
    phone_name: string;
    code: string;
    expires_ms: number;
    link: string;
    qr_svg: string;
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
    /** What became of a photo taken for a service (021). */
    photos: Record<ServicePhotoState, string>;
};

export type SharedProps = {
    /** The signed-in user's role; attendants have no web pages (010 FR-023). */
    role: Role | null;
    owner: Owner | null;
    shops: ShopSummary[];
    currentShop: CurrentShop | null;
    banners: Banner[];
    labels: Labels;
    /** The owner's count of void requests waiting in this shop; null without one. */
    pendingVoids: number | null;
    /** The owner's count of payments that need a look, of any day (026 AS6-9); null without a shop. */
    paymentsToCheck: number | null;
    /** The orders nobody paid yet (014 AS8-9). */
    unpaidOrders: number | null;
    /** The owner's count of active products low or below zero in this shop; null without one. */
    stockAlerts: number | null;
    /** What tablets sent that waits for the owner's word, and whether any ever did; null without a shop. */
    heldRecords: { waiting: number; ever: boolean } | null;
    /** Tablets that are offline and may still bring records (013 AS6-1). */
    offlineDevices: OfflineDevice[];
    /** What the frame around every page shows of the shop (011 US3); null without one. */
    frame?: Frame | null;
};

export type Frame = {
    server_now_ms: number;
    /** The shop's active machines, by name. */
    machines: FrameMachine[];
    open_shift: FrameShift | null;
};

export type FrameMachine = {
    id: string;
    name: string;
    kind: 'washer' | 'dryer';
    channel_id: string | null;
    /** `null` without a meter. */
    status: MachineStatus | null;
};

export type FrameShift = {
    id: string;
    attendant: string;
    opened_ms: number;
    expected: Money;
};

export type OfflineDevice = {
    name: string;
    last_seen_ms: number | null;
    waiting: number;
};

// Records as the owner screens get them (src/http/resources).

/** An account that opens meters of one maker. */
export type Account = { id: string; maker: string; username: string };

/** An amount and its words in the shop's currency (spec 003). React adds amounts only for the counter's running total. */
export type Money = { minor: number; text: string };

export type ItemKind = 'package' | 'washer' | 'dryer' | 'product' | 'service';

export type Attendant = {
    id: string;
    username: string;
    enabled: boolean;
    open_shift: boolean;
    created_ms: number;
};

export type PhoneRow = {
    id: string;
    name: string;
    enrolled_ms: number;
    last_seen_ms: number | null;
    /** Its version in words, such as 0.4.0; null when it was never heard. */
    app_name: string | null;
    update_ready: boolean;
    revoked_ms: number | null;
    missing: MissingRecords[];
    online: boolean;
    /** Records waiting on it at its last contact. */
    waiting: number;
    /** The last times it was away, newest first. */
    offline: { from_ms: number; to_ms: number }[];
    /** Its records whose time is not certain. */
    uncertain: number;
};

/** Numbers of a phone in a row that never arrived; `after_ms` is null before the first that did. */
export type MissingRecords = {
    first: number;
    last: number;
    after_ms: number | null;
    before_ms: number;
};

/** Whether the sale of an item asks for something (021). */
export type Asks = 'no' | 'optional' | 'required';

/** What an item asks for when it is sold (021). */
export type Asked = {
    asks_photo: Asks;
    asks_name: Asks;
};

/**
 * How an item is sold: on its own, only as an add-on, or only as a pick in a package (024). A product
 * that is not sold is only for the shop, and has no price (027).
 */
export type SoldAs = 'alone' | 'add_on' | 'choice' | 'not_sold';

/** How much of a product goes into one of an item (027). */
export type Use = { item_id: string; amount: number };
/** A part or pick of a package that does not use this product there. */
export type LeftOut = { part: string; item_id: string };
/** What a product comes in, such as a jug of 4,000 ml. */
export type Pack = { name: string; units: number };
/** A product that an item uses, as the owner's form and Prices show it. */
export type NamedUse = Use & { name: string; unit: string | null };
/** An item that uses a product, with how much; one for each variant. */
export type UsedBy = Use & {
    name: string;
    /** The item that it is a variant of (025). */
    family: { id: string; name: string } | null;
};

/** An add-on of an item, and the values of a variant that do not have it (025). */
export type OfferedAddOn = { id: string; not_for: string[] };

/** Of products and services: how they are sold; of the others: what they offer (024). */
export type AddOnSettings<AddOn = string> = {
    sold?: SoldAs;
    /** A single item can have it once. */
    one_only?: boolean;
    /** In the owner's order. */
    add_ons?: AddOn[];
};

export type CatalogueItem = Asked &
    AddOnSettings & {
        id: string;
        name: string;
        kind: ItemKind;
        /** The queue that a service goes to when it is sold (028). */
        queue_id: string | null;
        /** Services and products only: what its picture shows, and the number of its colour. */
        icon: string | null;
        colour: number | null;
        active: boolean;
        /** A variant that comes back when its item is put back (025). */
        retired_with_item?: boolean;
        /** Whether it was ever sold; and whether it was, or something offers it or has it in it. */
        was_sold?: boolean;
        in_use?: boolean;
        /** Null for a product that is not sold. */
        price: Money | null;
        price_from_ms: number;
        /** Products only (010 US2). */
        unit: string | null;
        on_hand: number | null;
        low_stock: number | null;
        low: boolean;
        pack?: Pack | null;
        /** The items that use this product. */
        used_by?: UsedBy[];
        /** What a service, a wash or a dry uses, in the owner's order. */
        uses?: NamedUse[];
        /** Packages only (018), in the owner's order. */
        parts?: PackagePart[];
        left_out?: LeftOut[];
        /** The names of what is on sale and offers it as an add-on, and has it in a choice (024). */
        offered_by?: string[];
        picked_in?: string[];
        /** No sale has it, or another variant of its item, so that it can be deleted (030). */
        never_sold?: boolean;
        /** The names of what offers or uses it, on sale or retired. */
        goes_from?: string[];
        /** A variant only (025): the id of its item, and of its value of each option. */
        family?: string;
        values?: string[];
        /** By the id of an add-on, the values that it is not for. */
        not_for?: Record<string, string[]>;
    };

/** One part of a package: a fixed item, or a choice of `items` with a name. */
export type PackagePart = {
    /** Of a choice; a fixed part has none. */
    name: string | null;
    quantity: number;
    items: string[];
    /** What a choice starts with; also the item of a fixed part. */
    usual: string | null;
};

export type Machine = {
    id: string;
    shop_id: string;
    name: string;
    kind: string;
    active: boolean;
    /** The channel of a meter that measures it. */
    channel_id: string | null;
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
    'start_in_gap' | 'end_in_gap' | 'stopped_midway' | 'meter_changed';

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
    /** Where the owner solves it; `lib/fixes.ts` words it. */
    next?: { href: string };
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

// The counter (spec 003 contracts/ui-props.md).

/** What the item form offers for a picture, in the order shown (016). */
export type PictureChoices = {
    icons: Record<'service' | 'product', { icon: string; name: string }[]>;
    colours: { colour: number; name: string }[];
};

/** `later` is for a sale that nobody paid when it was made (014 US8). */
export type Payment = 'cash' | 'method' | 'later';

/** The account that a payment code names (015). */
export type CodeAccount = {
    kind: 'personal' | 'business';
    /** Its name is null for a bank the server does not know. */
    bank: { id: string; name: string | null };
    account_name: string | null;
    account_end: string;
};

export type CodeReading = CodeAccount & {
    content: string;
    other_account: boolean;
};

export type MethodCode = CodeAccount & {
    id: string;
    full_name: string | null;
    /** Null until the owner tried it. */
    takes_amount: boolean | null;
    tried_ms: number | null;
};

/** A payment method in the owner's list (015 US6). */
export type PaymentMethodRow = {
    id: string;
    name: string;
    active: boolean;
    asks_reference: boolean;
    /** What the customer types to pay; null exactly when there is a code. */
    number: string | null;
    /** No payment was received with it. */
    can_delete: boolean;
    code: MethodCode | null;
};

/** A payment method of the shop, as the Counter offers it (015). */
export type CounterMethod = {
    id: string;
    /** What a sale names: the method as this page showed it. */
    version_id: string;
    name: string;
    asks_reference: boolean;
    /** Shown in place of a code; null exactly when there is one. */
    number: string | null;
    code: CounterCode | null;
};

/** Whom a method's code pays, for the card that shows it. */
export type CounterCode = {
    kind: CodeAccount['kind'];
    account_name: string | null;
    full_name: string | null;
    /** Null until the owner tried it. */
    takes_amount: boolean | null;
};

/** What one method took, under the name of its newest sale. */
export type MethodTotal = { id: string; name: string; total: Money };

/** What narrows the list of payments (026 contracts/owner-web.md "The page's address"). */
export type PaymentFilters = Record<
    | 'from'
    | 'to'
    | 'method'
    | 'show'
    | 'number'
    | 'shift'
    | 'day'
    | 'owner'
    | 'of'
    | 'attendant',
    string | null
>;

export type SaleState =
    'recorded' | 'void_pending' | 'voided' | 'void_rejected';

export type SaleLine = {
    item_name: string;
    item_kind: ItemKind;
    icon: string | null;
    colour: number | null;
    quantity: number;
    unit_price: Money;
    line_total: Money;
    /** Why it has no photo although one was required (021). */
    no_photo: NoPhoto | null;
    /** In the order taken. */
    photos: ServicePhoto[];
    /** What was in one package; empty for any other item. */
    parts: SalePart[];
    /** What was taken with its single items, on top of the line's price (024). */
    add_ons: SaleAddOn[];
};

export type SaleAddOn = {
    /** The single item of the line it was taken with, from 1. */
    piece: number;
    item_id: string;
    item_name: string;
    item_kind: ItemKind;
    icon: string | null;
    colour: number | null;
    quantity: number;
    unit_price: Money;
    total: Money;
    /** Why there is no photo although this required one and the item itself did not. */
    no_photo: NoPhoto | null;
};

export type SalePart = {
    item_id: string;
    item_name: string;
    item_kind: ItemKind;
    icon: string | null;
    colour: number | null;
    /** In one package. */
    quantity: number;
    /** What one costs by itself. */
    unit_price: Money;
    /** The name of the choice it was picked in. */
    choice: string | null;
    no_photo: NoPhoto | null;
    /** In the order taken. */
    photos: ServicePhoto[];
};

/** What became of a photo taken for a service, as in src/services/service_photos.rs. */
export type ServicePhotoState =
    'waiting' | 'never' | 'here' | 'changed' | 'missing' | 'erased';

/** A photo of what the customer left (021). It is never replaced. */
export type ServicePhoto = {
    id: string;
    /** Which one of the line's quantity it shows, from 1. */
    piece: number;
    /** The fingerprint of its file. */
    sha256: string;
    taken_ms: number;
    /** As that of its sale, or of the change that it came with. */
    time_certain: boolean;
    state: ServicePhotoState;
    erased_ms: number | null;
    /** It came with a change after the sale. */
    with_change?: boolean;
};

/** Why a sold item has no photo although it asked for one, as in src/models/asks.rs. */
export type NoPhoto = 'camera' | 'space' | 'skipped';

export type VoidInfo = {
    id: string;
    reason: string;
    requested_by: string;
    /** The phone it came from; null when made on the web. */
    device: string | null;
    requested_ms: number;
    arrived_ms: number;
    time_certain: boolean;
    decision: {
        outcome: 'approve' | 'reject';
        note: string | null;
        by: string;
        ts_ms: number;
    } | null;
    after_close: boolean;
};

/** Where the photo of a sale's receipt is; `waiting` is still on the tablet. */
export type PhotoState = 'none' | 'waiting' | 'here' | 'missing' | 'erased';

/** How a held sale or payment was paid and what its receipt says (015). */
export type SalePayment = {
    payment: Payment;
    /** Under the name it had then; null for cash. */
    method: { id: string; name: string } | null;
    reference: string | null;
    ref_source: 'typed' | 'read' | 'corrected' | null;
    /** What the photo said, when the number was corrected. */
    ref_read: string | null;
    photo: PhotoState;
    /** The amount read from the receipt, when it is not the sale's total. */
    receipt_amount: Money | null;
    /** The method was changed before the sale was made. */
    old_details: boolean;
    /** The method was deleted before the sale arrived. */
    deleted_method: boolean;
};

export type Sale = {
    id: string;
    /** Its order, when it sold a wash, a dry or a tracked service (014, 021). */
    order: OrderMade | null;
    /** The customer's name of a sale without an order, until it is erased (021). */
    name: string | null;
    ts_ms: number;
    arrived_ms: number;
    time_certain: boolean;
    recorded_by: string;
    by_owner: boolean;
    /** The shift it is in; null for an owner's sale with no shift. */
    place: { shift_id: string; attendant: string } | null;
    /** The phone it came from; null when made on the web. */
    device: string | null;
    total: Money;
    lines: SaleLine[];
    state: SaleState;
    voids: VoidInfo[];
    can_request_void: boolean;
    /** Nobody paid it yet (014 US8). */
    owed: boolean;
    /** The first made first. */
    payments: TakenPayment[];
    /** The changes of its photos, the last one first (021). */
    photo_changes: SalePhotoChange[];
    /** What it used beside what it sold; for the owner only (027). */
    used?: SaleUse[];
    /** The order it added to, and the sale that made that order (024 US8). */
    adds_to?: OrderMade & { sale_id: string };
    /** Those that added to its order later, the oldest first. */
    order_additions?: ExtraSale[];
    /** In place of lines when it added to an order. */
    add_ons?: ExtraAddOn[];
};

export type SaleUse = {
    product_id: string;
    name: string;
    unit: string | null;
    units: number;
    /** The name of the item that used it, as it was sold. */
    by: string;
    /** Its own picture; without these it has the plain one of a product. */
    icon?: string | null;
    colour?: number | null;
};

export type ExtraSale = {
    id: string;
    ts_ms: number;
    total: Money;
    voided: boolean;
};

/** What an extra sale added to a single item of the order. */
export type ExtraAddOn = SaleAddOn & {
    line: number;
    /** The name of the item that it was taken with. */
    with: string;
};

/** A photo added, replaced or removed after the sale (021 AS5-5). */
export type SalePhotoChange = {
    id: string;
    change: PhotoChange;
    /** The single item, by its number where there are several. */
    item: string;
    /** The one that went, or the one added. */
    photo: ServicePhoto;
    by: string;
    /** The device it was made on; null on the web. */
    phone: string | null;
    ts_ms: number;
    arrived_ms: number;
    /** It reached the server more than a minute after it was made. */
    late: boolean;
    time_certain: boolean;
    /** By the steps known now, the work had started. */
    after_start: boolean;
};

/** A payment, the same wherever it is shown (026 contracts/owner-web.md "A payment"). */
export type TakenPayment = {
    /** Of the later payment, or of the sale when it was paid at once. */
    id: string;
    sale_id: string;
    /** The page that has the whole sale. */
    sale_url?: string | null;
    later: boolean;
    ts_ms: number;
    arrived_ms: number;
    time_certain: boolean;
    /** Its order and customer, or what was sold. */
    name: string;
    sold: string;
    /** Under the name it had then; null for cash. */
    method: { id: string; name: string } | null;
    /** What the customer was shown to pay to. */
    account: { bank: string; end: string } | { number: string } | null;
    amount: Money;
    reference: string | null;
    ref_source: 'typed' | 'read' | 'corrected' | null;
    /** What the photo said, when the number was corrected. */
    ref_read: string | null;
    photo: PhotoState;
    photo_url: string | null;
    receipt: Receipt | null;
    /** What does not fit, the most important first. */
    doubts: PaymentDoubt[];
    /** `double`: another one was made first, so it pays nothing. */
    state: 'counted' | 'undone' | 'voided' | 'double';
    /** The method was changed before it was paid. */
    old_details: boolean;
    /** The method was deleted before it arrived. */
    deleted_method: boolean;
    by: string;
    device: string | null;
    by_owner: boolean;
    /** By someone else than who sold it. */
    taken_by_other: boolean;
    /** The requests to take it back, the newest first. */
    undos: VoidInfo[];
    can_undo: boolean;
    /** The owner saw it in the account; null for cash too. */
    received: Received | null;
};

export type Received = { by: string; ts_ms: number };

/** What was read from the photo of a receipt; it stays when the photo is erased. */
export type Receipt = {
    amount: Money | null;
    /** `YYYY-MM-DD` and `HH:MM`, as printed. */
    day: string | null;
    time: string | null;
    reference: string | null;
    instapay: string | null;
    account: string | null;
    account_name: string | null;
};

export type PaymentDoubt = {
    short: string;
    text: string;
    /** The other payment, when both have the same number. */
    id?: string;
    name?: string;
};

/** Money taken for an order that was sold in another shift, or on another day without one. */
export type EarlierPayment = {
    order: OrderRef;
    name: string | null;
    sold_ms: number;
    payment: TakenPayment;
};

/** A void request on the owner's list, with its sale. */
export type VoidRequestRow = VoidInfo & {
    sale: Sale;
    /** The payment to undo; null when the sale itself is to be voided. */
    payment: TakenPayment | null;
    shift_id: string | null;
};

export type ShiftAdjustment = {
    late_count: number;
    late: Money;
    voided_count: number;
    voided: Money;
    /** Payments of orders that were undone since. */
    undone_count: number;
    undone: Money;
    /** The owner's sales that turned out to belong to this shift, or below zero to another. */
    moved: Money | null;
    expected_now: Money;
    difference_now: Money | null;
};

export type ShiftOffline = {
    device: string;
    from_ms: number;
    to_ms: number;
    /** The shift's sales made in that time, which arrived after it. */
    late_sales: number;
};

export type ShiftSummary = {
    id: string;
    attendant: string;
    opened_ms: number;
    opened_arrived_ms: number;
    opened_certain: boolean;
    closed_ms: number | null;
    closed_arrived_ms: number | null;
    closed_certain: boolean | null;
    closed_by: string | null;
    /** The phones that opened and closed it; null when done on the web. */
    opened_device: string | null;
    closed_device: string | null;
    age_ms: number | null;
    float: Money;
    cash: Money;
    /** As stored when it was closed: with the float this gives `expected`; null while it is open. */
    cash_at_closing: Money | null;
    /** The part of `cash` the owner recorded; null when there is none. */
    owner_cash: Money | null;
    /** Only those used. */
    methods: MethodTotal[];
    methods_at_closing: MethodTotal[] | null;
    voided: Money;
    pending_count: number;
    expected: Money;
    counted: Money | null;
    difference: Money | null;
    /** What changed the expected cash since the closing; null when nothing did. */
    adjustment: ShiftAdjustment | null;
    /** Sales made after it closed; in none of its other figures. */
    after_closing: { count: number; cash: Money; methods: MethodTotal[] };
    /** The shifts open at the same time; `to_ms` is null while both are open. */
    overlaps: {
        id: string;
        attendant: string;
        from_ms: number;
        to_ms: number | null;
    }[];
    /** When its tablets were away from the server, in time order. */
    offline: ShiftOffline[];
    clock_flag: boolean;
};

/** One owner's sales of one of the shop's days with no shift open; no drawer, so nothing expected. */
export type NoShiftRow = {
    /** `YYYY-MM-DD` in the shop's zone. */
    date: string;
    owner_id: string;
    owner: string;
    /** Voided ones too; `cash` and `methods` leave them out. */
    sales: number;
    cash: Money;
    methods: MethodTotal[];
    voided: Money;
    last_ms: number;
};

/** The attendant's open shift on the owner's counter: who and since when only. */
export type OpenShift = {
    id: string;
    attendant: string;
    opened_ms: number;
    /** Who else has a shift open; the sale does not go there (013 AS6-3). */
    others: string[];
};

/** Where the money that the owner takes goes, and what it can be paid with. */
export type Till = { open_shift: OpenShift | null; methods: CounterMethod[] };

export type CounterItem = Asked &
    AddOnSettings<OfferedAddOn> & {
        id: string;
        name: string;
        kind: ItemKind;
        price: Money;
        /** A queue follows it (021). */
        tracked: boolean;
        /** Services and products only. */
        icon: string | null;
        colour: number | null;
        /** These three are set for products only. */
        unit: string | null;
        on_hand: number | null;
        low: boolean | null;
        uses?: Use[];
        /** Packages only (018), in the owner's order. */
        parts?: PackagePart[];
        left_out?: LeftOut[];
        /** A variant only (025): the id of its item, and of its value of each option. */
        family?: string;
        values?: string[];
    };

/** What the Counter is sent: also the products that are not sold, for what a sale uses of them (027). */
export type CounterRow = Omit<CounterItem, 'price'> & { price: Money | null };

export type * from './reconciliation';
export type * from './held';

export type StockEntryType =
    | 'opening'
    | 'stock_in'
    | 'sold'
    | 'used'
    | 'voided_back'
    | 'write_off'
    | 'count'
    | 'reversal';
export type WriteOffReason = 'damaged' | 'expired' | 'shop_use' | 'other';
export type StockRangeFilters = { from: string | null; to: string | null };
export type StockRangeFields = Partial<Record<'from' | 'to', string>>;

/** One product's stock line on the stock list (010 US3). */
export type StockRow = {
    item: {
        id: string;
        name: string;
        unit: string | null;
        icon: string | null;
        colour: number | null;
        low_stock: number | null;
        on_hand: number;
        low: boolean;
        below_zero: boolean;
        last_count_ms: number | null;
        sold?: SoldAs;
        pack?: Pack | null;
        /** A variant only (025): its item, and its value of each option. */
        family?: { id: string; name: string; options: string[] };
        values?: string[];
    };
    /** Off the price list, with units left. */
    retired: boolean;
    missing: number;
    /** Null for a product that is not sold: it has no price. */
    missing_value: Money | null;
    surplus: number;
    surplus_value: Money | null;
};

export type StockReport = {
    opening: number;
    closing: number;
    by_type: Partial<Record<StockEntryType, number>>;
    missing: number;
    missing_value: Money | null;
    surplus: number;
    surplus_value: Money | null;
};

/** What one item used of a product over the days (027 US5). */
export type StockUse = {
    /** The item that used it. */
    item_id: string;
    name: string;
    units: number;
    /** Units that voids put back. */
    put_back: number;
    /** For its picture, which it has only when these are given. */
    kind?: ItemKind;
    icon?: string | null;
    colour?: number | null;
};

export type StockEntryRow = {
    entry: {
        id: string;
        item_id: string;
        type: StockEntryType;
        delta: number;
        counted: number | null;
        expected: number | null;
        reason: WriteOffReason | null;
        note: string | null;
        reverses_id: string | null;
        sale_id: string | null;
        void_decision_id: string | null;
        /** The item that used it; null for any other entry (027). */
        used_by_id?: string | null;
        used_by_name?: string | null;
        ts_ms: number;
    };
    arrived_ms: number;
    time_certain: boolean;
    /** A count's difference as worked out now; `entry.delta` is the one when counted. */
    variance: number | null;
    recorded_by: string | null;
    /** The phone it came from; null when made on the web. */
    device: string | null;
    /** The name of the package that it was sold in (018); null for any other entry. */
    package: string | null;
    /** The name of the item that it was an add-on of (024); null for any other entry. */
    with: string | null;
    /** The page that has the whole sale; null for an entry without one (027). */
    sale_url?: string | null;
    reversed: boolean;
    reversible: boolean;
};
export type * from './queue';

/** A registered meter on Meters. */
export type MeterRow = {
    id: string;
    mac: string;
    ip: string | null;
    maker: string;
    model: string;
    /** How it is fitted, for its picture. */
    kind: string;
    /** The name it has in its maker's app. */
    name: string | null;
    /** That app, as the maker calls it: "the … app". */
    app: string;
    /** Whether it can switch what it measures. */
    has_switch: boolean;
    enabled: boolean;
    state: string;
    /** The state in words; a server-side gap reads No reading (spec 009). */
    word: string;
    sign_in: SignIn;
    account_id: string | null;
    /** When the password was set: the account's, or its own. */
    password_set_ms: number | null;
    /** That password is missing or was refused. */
    password_needed: boolean;
    /** It can have a password of its own, and has none set. */
    open: boolean;
    channels: MeterChannel[];
};

/** One thing that a meter measures. */
export type MeterChannel = {
    id: string;
    /** From 1. */
    number: number;
    machine_id: string | null;
    /** Its clamp is the wrong way round. */
    reversed: boolean;
    last_reading: { ts_ms: number; power_w: number } | null;
};
