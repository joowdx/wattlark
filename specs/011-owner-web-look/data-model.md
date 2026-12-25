# Data Model: Owner Web Screens, New Look and Owner Sales

Both tables below are edited in place in
`database/migrations/2026_12_06_000009_create_pos_tables.rs` (nothing is deployed). No table is added.
A development database is reset, or its open owner shift closed by hand first.

## sales (changed)

| Column | Change | Rule |
|--------|--------|------|
| `shift_id` | `NOT NULL` → nullable | The shop's open shift when the server recorded the sale; null when there was none |
| `recorded_by` | none | Names the owner or the attendant; "owner's sale" is read from this user's role |

Database rules, on insert:

- With a `shift_id`: that shift is open (as now) and belongs to the same shop (the foreign key).
- Without one: `phone_id` is null, and the shop has no open shift.
- Updates and deletes stay refused.

Application rules (`src/actions/sales.rs`, research R1):

| Caller | Shop's open shift | Sent with the sale | Result |
|--------|-------------------|--------------------|--------|
| Owner, web | none | null | stored with no shift |
| Owner, web | A | A | stored in A |
| Owner, web | A or none | anything else | `409 sale_place_changed`, nothing stored |
| Owner, web | any | a `submit_key` already stored | the stored sale |
| Attendant, app | their own | (not sent) | stored in it, as now |
| Attendant, app | none, or another's | (not sent) | refused, as now |

The lines, prices, stock entries and audit entry are written as for any sale. The audit data keeps
`shift_id`, null when there is none.

## catalogue_items (changed)

| Column | Type | Rule |
|--------|------|------|
| `colour` | INTEGER, nullable | 0–11; present exactly when `kind = 'product'`; set when the item is added and never changed |

Chosen by the server: the least used number among the shop's products, skipping those of the product's
two neighbours by name (research R12). It is presentation, so it is not in the audited item data and
has no form field.

## Shift (rules changed, no new column)

- Opened only through the attendant app.
- `expected = float + cash sales in the shift`, the owner's included. Fixed at close, as now.
- `ShiftTotals` gains `owner_cash_minor`: the part of `cash_minor` from sales an owner recorded. Voided
  sales are left out of both.
- A void approved after the close is an adjustment, whoever recorded the sale (003).

## Void (rule changed)

| Who asks | Which sale | Result |
|----------|-----------|--------|
| Owner | any in their shops, with or without a shift | approved at once |
| Attendant | one they recorded, in their open shift | waits for the owner |
| Attendant | one the owner recorded | `403 owner_sale` |

## Derived, never stored

**No-shift day row** (Shifts page): one per shop, local day and owner that has no-shift sales.

| Field | From |
|-------|------|
| `date` | the sale's day in the shop's time zone |
| `owner` | `recorded_by`'s username |
| `sales` | number of sales, voided ones included |
| `cash`, `gcash` | totals of sales that are not voided |
| `voided` | total of voided sales |
| `last_ms` | time of the last sale; places the row among the shifts |

**Attributed shift of a no-shift sale** (machine check only): 004's `attribute(ts_ms, shifts, grace)`.
Never written, never used for cash.

**No-shift scope** (machine check, day or range): one row per machine with sold, voided, counted, blind
stretches and a verdict, from the sales and cycles attributed to no shift.

Every sale is counted once in the machine check: in the row of its own shift, of the shift whose grace
window it falls in, or of the no-shift scope.

## Highlight choice (browser only)

Cookie `accent`: `green`, `amber` or `sky`. Anything else, or nothing, is green. Not in the database, not in
the change history.
