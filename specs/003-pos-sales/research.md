# Research: POS Sales with Attendant Logins

Decisions for 003, built on the Laravel for Rust app as it stands after 001, 002, 005 and 007
(`src/`, `resources/js`, `database/migrations`). Framework behaviour was checked against the
bundled `laravel-rust` 0.2.0 docs (`authentication.md`, `authorization.md`, `session.md`,
`migrations.md`). Nothing is deployed, so every schema change edits a migration in place or adds a
new one; there is no data to carry over.

## R1. The attendant role lives in `users`

**Decision**:
- `database/migrations/0001_01_01_000000_create_users_table.rs`: `role IN ('owner',
  'attendant')` and a new `enabled INTEGER NOT NULL DEFAULT 1` column, edited in place.
- The new migration `2026_12_05_000008_create_pos_tables.rs` adds `users.shop_id` with `ALTER
  TABLE users ADD COLUMN shop_id TEXT REFERENCES shops (id)`. `users` is created before `shops`,
  and an added nullable column with a foreign key is valid in SQLite and PostgreSQL alike.
- `Role::Attendant` joins `Role::Owner` in `src/models/user.rs`, with `shop_id: Option<Uuid>` and
  `enabled: bool`. The rule "an attendant has a shop, the owner has none" is kept by
  `actions::attendants::create` (the only way to add an attendant) and checked by a model test.

**Rationale**: logins stay unique across both roles through the existing `users.username UNIQUE`,
and the session guard, the audit actor and `Authenticated<User>` keep working unchanged.

**Alternatives**: a separate `attendants` table (two actor keys, two guards, no shared
uniqueness); a cross-column CHECK added by `ALTER TABLE` (SQLite cannot add table constraints to
an existing table).

## R2. Audit entities and actions

**Decision**: edit the CHECK lists in
`database/migrations/2026_12_04_000004_create_audit_log_table.rs` in place and add the matching
variants to `AuditEntity` / `AuditAction` in `src/models/audit_entry.rs`:
- entities: `item`, `shift`, `sale`, `void`;
- actions: `set_price`, `open`, `close`, `record`, `request`, `approve`, `reject`.

User changes reuse `user` with `create`, `enable`, `disable` and `set_password`. Retiring an item
is `update` with `{"active": false}`, like a machine.

**Rationale**: one chain (principle II), no rebuild, since there is no old database to migrate.

## R3. Money

**Decision**:
- Amounts are integer centavos (`*_minor`, `i64`) in every table and type.
- `src/support/money.rs` holds `Money(i64)`: parse `"1240"` / `"1240.5"` / `"1240.50"`, refuse a
  sign, a thousands separator or more than two decimals; checked add and multiply; format with the
  shop's currency symbol and thousands separators (`₱1,240.00`). It sits beside `mac.rs` and
  `shop_time.rs` as a small value type; 004 reuses it.
- An `amount` validation rule in `src/rules.rs` wraps the parser, so a bad amount is a field error
  saying "Type the amount like 1240.50, without commas".
- Amounts travel to React as both `*_minor` (number) and a formatted string; React never does money
  arithmetic.
- `shops.currency` (ISO code, default `PHP`), edited in place in the shop-tables migration. The
  shop settings form may change it only while the shop has no sale.

**Rationale**: SC-002 needs totals exact to the centavo; integer arithmetic has no drift and needs
no new crate.

## R4. Append-only enforced by the database

**Decision**: triggers in `database/migrations/2026_12_04_000006_add_append_only_rules.rs`, like
001 and 002:
- `item_prices`, `sales`, `sale_lines`, `void_requests`, `void_decisions`: no UPDATE, no DELETE.
- `shifts`: no DELETE; UPDATE only while `closed_ms IS NULL`, and only the close columns may go
  from NULL to a value.
- `catalogue_items`: no DELETE; `id`, `shop_id`, `kind` and `created_ms` never change.
- `users`: no DELETE (attendants are disabled, never removed).
- `void_requests_one_live`: INSERT is refused when the sale already has a request with no decision
  or with an approval.

**Rationale**: principle II; a bug cannot rewrite a sale through the app.

## R4a. Catching a direct change to stored records (AS3-9, SC-003)

Triggers stop changes made through the app's connection, but someone with the database file can
drop a trigger and edit a row. Today's verification (`AuditEntry::verify_chain`) walks only the
audit chain, so such an edit would go unnoticed.

**Decision**: a ledger check, `src/services/sales_ledger.rs`, compares the POS rows with the
audit entries written in the same transaction:
- every `sales` row (with its `sale_lines`), `shifts` row (open, and close once closed),
  `item_prices` row, `void_requests` row and `void_decisions` row has exactly one matching audit
  entry (same `entity_id`, and the row's canonical data equals the entry's `data`);
- every POS audit entry has its row.

`AuditGate::verify` runs the chain walk, then the ledger check; a mismatch is reported as
`ChainStatus::Broken` naming the audit entry (or, for a row with no entry, a new
`ChainStatus::Unrecorded { entity, id }`), and the gate stops writes as for a broken chain. So the
audit `data` for these entries carries every stored column the check compares (data-model.md
"Audit entries").

**Alternatives**: hashing each sale row into its own chain (a second chain to verify); trusting
triggers alone (a dropped trigger leaves no trace).

## R5. One open shift per shop

**Decision**: `CREATE UNIQUE INDEX shifts_one_open ON shifts (shop_id) WHERE closed_ms IS NULL`
(valid in PostgreSQL too). `actions::shifts::open` checks first so the refusal names who has the
open shift (`409 shift_open`); the index makes the race safe.

## R6. Recording a sale exactly once (FR-009, SC-005)

**Decision**:
- The counter page props carry a `submit_key` (128 random bits from `laravel::str::random`),
  issued by the server each time the page renders after a recorded sale.
- `sales` has `UNIQUE (shop_id, submit_key)`. A repeat post with a known key returns the existing
  sale, so a retry redirects to the counter with the same "Recorded" notice.
- The React form also disables its button while processing (Inertia `useForm().processing`).

**Rationale**: the key survives a dropped connection after commit and needs no client state
beyond the prop.

**Alternatives**: a key made by the browser (`crypto.randomUUID`) works too, but a server-issued
key keeps the rule on the Rust side (principle I); a submit lock alone fails on retries.

## R7. Stale prices at the counter

**Decision**: each posted line carries the unit price the screen showed (`shown_minor`). If the
current price differs, nothing is recorded: the action refuses with `422`-style field errors on the
line (`lines.N.item`: "Price changed from ₱60.00 to ₱70.00"), Inertia keeps the form, and the
reloaded props carry the new price.

## R8. Prices over time and names at the time of sale

**Decision**: `item_prices(item_id, price_minor, from_ms, set_by)` is append-only; the current
price is the newest row. A sale line copies `item_name`, `item_kind` and `unit_price_minor`, so a
rename or price change never alters a past sale (FR-006, AS2-5, AS2-6). Machines are never deleted,
so a line keeps its `machine_id` and shows the machine's name even after it is retired.

## R9. Voids (clarification Q1)

**Decision**:
- `void_requests` and `void_decisions` are separate append-only tables; a decision names one
  request (`UNIQUE (request_id)`) with outcome `approve` or `reject` and an optional note.
- An owner's direct void is one action writing a request and an approval in one transaction, both
  by the owner.
- A sale's state is derived, never stored: `recorded`, `void_pending`, `voided`, `void_rejected`
  (a new request is then allowed).
- Totals count a sale unless it has an approved void. At close, `expected_minor` counts cash sales
  without an approval at that moment; an approval after the close is shown on the shift page as a
  later adjustment and the close is never changed (AS3-7).

## R10. GCash (clarification Q2)

**Decision**: `sales.payment IN ('cash', 'gcash')`; `gcash_ref` is required for GCash and NULL
for cash (CHECK), a trimmed string of letters and digits, 6–32 characters. Reuse is checked in the
same transaction: refused when the reference is on another sale of the shop that has no pending or
approved void, and the refusal names that sale's time and total. Not a UNIQUE index, because a
voided sale's payment may be re-recorded. Only cash counts toward expected cash.

## R11. Ending attendant sessions and the idle limit (FR-002, FR-020)

**Decision**:
- The session driver is `database` (`SESSION_DRIVER=database`), so `sessions.user_id` names every
  session of a user. Disabling an attendant or setting a new password deletes their `sessions`
  rows and clears `remember_token` in the same transaction: the next request is a guest.
- Sign-in (`actions::logins::attempt`) refuses a disabled user with the same "wrong username or
  password" message and counts it toward the rate limit.
- `SESSION_LIFETIME` stays 720 minutes for the owner (spec assumption). A middleware
  `attendant_idle` keeps `last_active_ms` in the session (read through `laravel::now()`); an
  attendant idle for 15 minutes is logged out and sent to `/login`. The open shift is untouched.
- Closing a shift as an attendant logs them out (`auth.logout()`) and shows the closing summary on
  the sign-in page through a flash.

**Rationale**: deleting the rows ends sessions at once on every device, which the password
fingerprint alone would only do on the next request and not for a disable.

## R12. Who may do what

**Decision**:
- `owner_only` route middleware in `src/http/middleware/roles.rs` wraps every existing owner route
  group in `src/routes/web.rs` and every route in `src/routes/api.rs`: an attendant gets `403`
  (the Inertia `Error` page "Not available for attendant accounts", or the JSON refusal on `/api`).
  New owner screens go in the same groups.
- Counter routes are open to both roles. Per-record rules are `#[policy]` structs kept with their
  models (`ShiftPolicy`, `SalePolicy`, `VoidRequestPolicy`): the owner may act on anything; an
  attendant only on their own open shift of their shop and its sales. A record outside the
  attendant's reach is `404`, not `403` (AS5-2, AS5-5).
- `HandleInertiaRequests` shares only the attendant's own shop, so the existing `{shop}` check
  already answers `404` for another shop; it also shares `role` and, for the owner,
  `pendingVoids` for the current shop (AS3-8, FR-022).
- `GET /` sends an attendant to their shop's counter.

**Rationale**: one middleware closes every existing owner route at once, and the SC-004 sweep can
walk `route:list` to prove it.

**Alternatives**: a policy check in every existing handler (many edits, easy to miss one).

## R13. Screens

**Decision**: Inertia React pages in the starter-kit shadcn look (`resources/js/components/ui`).
- **Counter** (`pages/Counter.tsx`, attendant layout `layouts/CounterLayout.tsx` with the shop,
  the login and "Sign out"; the owner sees it inside `AppLayout`). States: no open shift (open
  form); another person's shift is open (names them; the owner gets a link to close it); own open
  shift (sale form, this shift's sales with void state and a "Request void" action, close form).
  The sale form holds lines in `useForm` state: item select, machine select (only active machines
  of the item's kind, shown only for machine services), quantity, and the shown price; then cash or
  GCash with the reference.
- **Owner**: `Attendants.tsx`, `Catalogue.tsx`, `Shifts/Index.tsx`, `Shifts/Show.tsx`,
  `VoidRequests.tsx`, `ItemSales.tsx`. The sidebar gains a "Sales" section (Counter, Shifts,
  Voids with the pending count, Item totals); Attendants and Catalogue join the Setup section.
- Every rule (kind/machine match, totals, GCash reuse, price check) is decided by the server; React
  shows the server's field errors.

## R14. Testing

**Decision**:
- `#[laravel::test]` feature tests through `app.get` / `app.post`, one file per story:
  `tests/f003_counter.rs` (US1), `f003_setup.rs` (US2), `f003_voids.rs` (US3), `f003_shifts.rs`
  (US4), `f003_boundaries.rs` (US5 and the SC-004 sweep). Names carry the ID: `f003_as1_5_…`,
  `f003_sc002_…`; `("003", "003")` joins `SPECS` in `src/support/parity.rs`.
- `tests/f003_append_only.rs`: direct UPDATE/DELETE on each new table is refused, and a direct
  change is reported by history verification (AS3-9, SC-003).
- `tests/f003_money.rs`: parse, format and the SC-002 hand-count suite over generated shifts.
- SC-004: walk every owner route from `laravel route:list --json` as an attendant, expect `403`.
- SC-007: the 005 secrets-never-leak test is extended with an attendant password.
- Browser (`tests/browser_counter.rs`, existing `browser_common`): counter at 360 px with axe, a
  double tap on "Record sale" stores one sale, keyboard-only sale entry, no request leaves the
  origin (SC-008).
- Owner gate: SC-001 (a two-item sale in under 20 s on a phone) is a timed walk-through.
