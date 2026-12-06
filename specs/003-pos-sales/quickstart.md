# Quickstart: validating POS sales (003)

## Prerequisites

- The repo builds (`cargo build`, `npm run build`; the browser tests need the built assets).
- A fresh database: nothing is deployed, so migrations are edited in place.

  ```bash
  laravel migrate:fresh
  ```

## 1. Automated checks

```bash
cargo test f003_
```

Expected:
- `f003_attendants`, `f003_catalogue`: attendants, password reset, disable, the price list and
  price history (US2).
- `f003_counter`, `f003_sales`, `f003_sales_once`: open, sell (cash and GCash), machine choice,
  close, retries (US1).
- `f003_voids`, `f003_voids_scope`: request, approve, reject, owner void, after-close adjustment
  (US3).
- `f003_shifts`, `f003_shift_detail`: the shifts list, filters, the shift page, owner close, item
  totals (US4).
- `f003_boundaries`, `f003_lanes`: attendant scope, idle limit, sign-out at close, and the SC-004
  sweep of every owner route from `laravel route:list --json` (US5).
- `f003_append_only`: direct UPDATE/DELETE on the new tables is refused (AS3-9).
- `f003_ledger_check`: a direct change past the triggers is reported by history verification
  (SC-003).
- `f003_money`: amount parsing and formatting, and the SC-002 hand-count suite.

```bash
cargo test browser_counter
```

The counter at 360 px with axe, a double tap that stores one sale, keyboard-only entry, and no
request leaving the origin (SC-005, SC-008, FR-019).

The parity test must list no missing 003 acceptance ID, and the 005 route and secrets tests must
still pass:

```bash
cargo test -- parity f005_routes f001_secrets_never_leak
```

## 2. Lint and types

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
npm run types && npm run lint && npm test
```

## 3. By hand (no plug needed)

1. Start the app and finish setup as the owner; add a shop with one washer and one dryer.
2. Setup → Price list: add "Wash" (washer, 60), "Dry" (dryer, 50), "Detergent" (other, 15).
   Setup → Attendants: add `ana` with a password.
3. Sign in as `ana` in a private window at 360 px wide. Expected: the counter, with no owner
   navigation. Open a shift with a float of 500.
4. Ring up Wash on the washer plus Detergent ×2, cash; then Dry, GCash with a reference.
   Expected: both in the shift's list; the same GCash reference on a third sale is refused,
   naming the sale that has it.
5. Request a void of the first sale with a reason. As the owner, the sidebar shows "Voids (1)";
   approve it. Expected: the sale shows as voided on the counter and leaves the totals.
6. As the owner, change the price of "Wash" to 70 while `ana`'s counter is open, then record a
   wash there. Expected: refused with the old and new prices; recording again uses 70.
7. Close the shift with a counted amount. Expected: `ana` is signed out and sees expected cash,
   counted, difference and the GCash total. The owner's Shifts page lists the shift with the same
   numbers.
8. Try any owner URL as `ana` (for example `/shops/{id}/machines`). Expected: "Not available for
   attendant accounts".

## 4. Owner gate (SC-001, not automated)

On a phone, with the counter open, an attendant records a two-item sale, picking the machine, in
under 20 seconds, timed by the owner. Record the result in
`specs/003-pos-sales/owner-gate.md`.
