# Contract: Inertia props

Rust resources live in `src/http/resources/` (one file per domain: `attendants.rs`,
`catalogue.rs`, `shifts.rs`, `sales.rs`); TypeScript types in `resources/js/types/index.ts`.
Every amount is sent twice: `*_minor` (integer centavos) and a formatted string from
`support::money` (`"₱1,240.00"`). React never adds amounts. Times are epoch ms, shown with the
existing `ShopTime` component in the shop's time zone.

## Shared props (`HandleInertiaRequests`)

```ts
role: 'owner' | 'attendant';          // new
owner: User | null;                   // unchanged name; now any signed-in user, with role
shops: ShopChoice[];                  // an attendant gets only their shop
currentShop: { id; name; time_zone; gap_threshold_s; currency };   // + currency
pendingVoids: number | null;          // owner only, for the current shop (AS3-8, FR-022)
```

## Shared shapes

A sale's payment and the totals by method are as changed by
[015](../../015-payment-methods/contracts/owner-web.md), which also adds the marks of a receipt.

> **Changed by 014**: `SaleLine.machine` and the Counter's `machines` are gone: a machine belongs to an order's
> wash or dry. A sale has its order's number and when it was paid, and every figure counts money taken. A shift
> also lists the orders not paid and the payments for earlier orders, and `ItemSales` has `Not paid yet`:
> [014's web contract](../../014-laundry-queue/contracts/owner-web.md).

```ts
type Money = { minor: number; text: string };

type SaleLine = {
  item_name: string; item_kind: 'washer' | 'dryer' | 'other';
  machine: { id: string; name: string } | null;
  quantity: number; unit_price: Money; line_total: Money;
};

type VoidInfo = {
  id: string; reason: string; requested_by: string; requested_ms: number;
  decision: { outcome: 'approve' | 'reject'; note: string | null; by: string; ts_ms: number } | null;
  after_close: boolean;               // decided after the shift closed (AS3-7)
};

type Sale = {
  id: string; ts_ms: number; recorded_by: string;
  payment: 'cash' | 'method'; method: { id; name } | null; reference: string | null;   // 015
  total: Money; lines: SaleLine[];
  state: 'recorded' | 'void_pending' | 'voided' | 'void_rejected';
  voids: VoidInfo[];                  // newest first
  can_request_void: boolean;          // from SalePolicy
};

type ShiftSummary = {
  id: string; attendant: string; opened_ms: number; closed_ms: number | null;
  closed_by: string | null; age_ms: number | null;     // open shifts only
  float: Money; cash: Money; methods: { id; name; total: Money }[]; voided: Money;     // 015
  pending_count: number;
  expected: Money; counted: Money | null; difference: Money | null;
  adjustment: Money | null;           // approvals after close
  clock_flag: boolean;                // spans a clock_adjusted event
};
```

## `Counter`

```ts
state: 'closed' | 'other_open' | 'own_open';
open_shift: ShiftSummary | null;      // other_open: attendant and opened time only
items: { id; name; kind; price: Money }[];            // active, by name
machines: { id; name; kind: 'washer' | 'dryer' }[];   // active, washers first, by name (019 FR-031)
sales: Sale[];                        // own_open: this shift, newest first
submit_key: string;                   // own_open (research R6)
recording_stopped: boolean;           // audit chain broken (FR-021)
closing: ShiftSummary | null;         // flashed after an attendant closes (shown on /login)
```

Empty `items` shows "No items to sell yet. Ask the owner to add the price list." A machine
service with no active machine of its kind shows "No active washer/dryer in this shop."

## `Attendants`

```ts
attendants: { id; username; enabled: boolean; open_shift: boolean; created_ms }[];
```

## `Catalogue`

```ts
items: { id; name; kind; active: boolean; price: Money; price_from_ms: number }[];
kinds: ['washer', 'dryer', 'other'];
```

## `Shifts/Index`

```ts
filters: { attendant: string | null; from: string | null; to: string | null };  // YYYY-MM-DD
attendants: { id; username }[];       // filter choices, owner included
shifts: ShiftSummary[];               // newest first
totals: { float; cash; methods; voided; expected; counted; difference: Money };
```

## `Shifts/Show`

```ts
shift: ShiftSummary;
sales: Sale[];                        // oldest first, as rung up
pending_at_close: VoidInfo[];         // closed shifts (AS3-7)
can_close: boolean;
```

## `VoidRequests`

```ts
requests: (VoidInfo & { sale: Sale; shift_id: string })[];   // pending first, then latest decided
```

## `ItemSales`

```ts
filters: { from: string | null; to: string | null };
rows: { item_id; name; kind; quantity: number; amount: Money }[];
total: Money;
```
