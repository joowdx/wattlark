# Contract: Inertia props

Rust resources in `src/http/resources/reconciliations.rs`; TypeScript types in
`resources/js/types/index.ts`. Counts are integers; every word shown for a verdict, cause or
state comes from `labels.rs` in the props (`*_label`), so React never words a verdict itself.
Times are epoch ms, shown with `ShopTime`.

## Shared shapes

```ts
type Period =
  | { kind: 'shift'; shift_id: string; attendant: string; opened_ms: number; closed_ms: number | null }
  | { kind: 'days'; from: string | null; to: string | null; attendant: string | null };

type Verdict =
  | 'not_metered' | 'not_validated' | 'more_counted' | 'cannot_check'
  | 'more_sold' | 'uncertain' | 'matches';

type Stretch = {
  from_ms: number; to_ms: number; open: boolean;   // open: still going ("until now")
  cause: string; cause_label: string; shop_wide: boolean;
};

type MachineRow = {
  machine: { id: string; name: string; kind: 'washer' | 'dryer'; active: boolean };
  sold: number; voided: number; voided_after_close: boolean; pending: number;
  counted: number; counted_low: number;     // equal unless boundaries are uncertain
  at_least: boolean;                        // "at least N"
  uncertain_cycles: number; in_grace: number; unrecognised: number;
  verdict: Verdict; by: number | null;      // the difference for more_counted / more_sold
  verdict_label: string;                    // "2 more counted than sold"
  causes_label: string | null;              // possible causes, e.g. "an unpaid run, or a sale not recorded"
  stretches: Stretch[];                     // this machine's own, not shop-wide
  href: string;                             // the machine page for the same period
};
```

## `Reconciliation/Index`

```ts
period: Period;
attendants: { id: string; username: string }[];   // for the filter, days only
rows: MachineRow[];                               // disagreements first, then washers first, by name (019 FR-031)
shop_stretches: Stretch[];                        // shop-wide, listed once (FR-011)
no_shift: { machine_id: string; name: string; count: number; times_ms: number[] }[];  // days only, no attendant
totals: { sold: number; counted: number; at_least: boolean; by_verdict: Record<Verdict, number> };
open: boolean;                                    // the shift or today is still running: "so far"
```

- **Changed by 014**: `sold` counts the washes and dries put in a machine. A row also says how many are not paid
  yet and gives a hint when a load may have been started unmarked; the shift lists what is sold and waiting and
  what was not done: [014's web contract](../../014-laundry-queue/contracts/owner-web.md).
- Empty `rows` (no sale, no cycle, no machine): "No machine sales or cycles in this period."
- `open` shows "Still running. These numbers will change." above the table.

## `Reconciliation/Machine`

```ts
period: Period;
machine: MachineRow['machine'];
row: MachineRow;                                  // the same row as on Index
shop_stretches: Stretch[];
entries: (
  | { kind: 'sale'; ts_ms: number; attendant: string; item: string; quantity: number;
      state: 'recorded' | 'void_pending' | 'voided' | 'void_rejected'; state_label: string }
  | { kind: 'cycle'; started_ms: number; ended_ms: number | null; status: 'in_progress' | 'complete' | 'incomplete';
      flags: string[]; flags_label: string | null; in_grace: boolean }
  | { kind: 'stretch'; stretch: Stretch }
  | { kind: 'unrecognised'; started_ms: number; ended_ms: number | null }
)[];                                              // by time, then stretch, sale, cycle, unrecognised
```

- **Changed by 014**: in place of the sale, the entry is an order put in the machine (`Put in: 27, Wash`), at the
  time it was put in.
- No entry links to another entry and none names a mode or programme (FR-005, AS4-3).
- A cycle in the grace window reads "Started after the close, counted in this shift".

Both pages use the starter-kit shadcn components already installed (`Card`, `Badge`, `Alert`,
`Select`, `Button`), and the date filter reuses the Shifts page's date pickers.
