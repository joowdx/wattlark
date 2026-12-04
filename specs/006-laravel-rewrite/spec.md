# Feature Specification: Laravel Rewrite

> **Superseded** by `specs/007-laravel-rust/` (2026-12-04): this targeted PHP on Laravel by
> mistake; the owner asked for Laravel for Rust. Kept for history and as reference.

**Feature Branch**: `006-laravel-rewrite`

**Created**: 2026-12-04

**Status**: Draft

**Input**: User description: "Rewrite the wattlark production server in PHP on Laravel (constitution
v2.0.0, Principle I). The Laravel app must reach parity with the existing Rust implementation of
specs 001 metering core and 005 owner admin UI — same behaviour for the owner, same acceptance
criteria (every existing acceptance ID gets a Laravel test), same append-only and hash-chained
audit guarantees, same offline shop-LAN operation and security constraints. Existing shop data
(SQLite database) must carry over without loss and with the audit chain still verifying. Spec 003
POS sales is then planned against Laravel, not Rust. Once parity is shown, the Rust crates are
removed."

## Clarifications

### Session 2026-12-04

- Q: Is any real shop running the Rust server today with data that must be kept? → A: No. Only
  bench and test databases exist, so there is no live switch-over. Migration is a tested tool
  with written steps, for bench data.
- Q: Should the owner screens be ported as they are, or redesigned? → A: Redesigned and rewritten
  now, as part of this feature, as an Inertia + React app (owner's decision). Spec 005's
  capabilities and rules still hold; its page layout and HTML do not.
- Q: Are the design approval and the 003 re-plan acceptance scenarios? → A: No. They are owner
  gates (FR-003b, FR-014), because Principle V needs an automated test for every acceptance
  scenario and neither can have one.

## User Scenarios & Testing *(mandatory)*

The owner should notice no difference in what the server does. Everything specs 001 and 005
promise keeps holding, and bench databases come across whole.

### User Story 1 - The plugs keep recording (Priority: P1)

On the new server, every enabled plug is polled and recorded as before. Every gap is recorded with
its cause. A plug that moves address is found again, and only one poller ever talks to a plug.

**Why this priority**: the readings are the independent witness (Principle III). A rewrite that
records less is a regression no screen can hide.

**Independent Test**: run the new server with the fake plug driver and with one real plug on the
bench. Every acceptance scenario of spec 001 (US1-AS1 … US4-ASn) passes against it.

**Acceptance Scenarios**:

1. **US1-AS1** — **Given** the new server and the acceptance scenarios of spec 001, **When** each
   is run against the new server, **Then** each passes under the same ID, with the same outcome
   the Rust server gives.
2. **US1-AS2** — **Given** one real P110M plug registered on a machine, **When** the new server
   runs for one hour, **Then** readings cover at least as many seconds as the Rust server covered
   in an hour on the same plug, and every missing second falls inside a recorded gap.
3. **US1-AS3** — **Given** the new server is recording, **When** a second server instance
   (old or new) is started on the same data, **Then** the second instance refuses to poll and
   says why.

---

### User Story 2 - The owner works on redesigned screens that do everything 005 does (Priority: P1)

The owner signs in, manages shops, machines, accounts and plugs, watches live status, reads
events and checks the system page on new screens with a new design, on a phone or a desktop,
with no internet. Every capability and rule of spec 005 is still there.

**Why this priority**: the screens are how the owner runs the shop. Redesigning them now, before
POS (003) adds attendant screens, avoids building two generations of UI.

**Independent Test**: every acceptance scenario of spec 005 (AS1-1 … AS6-3), restated against the
new screens, passes. That includes the browser checks: 360 px width, keyboard use, double submit,
live regions and the accessibility scan.

**Acceptance Scenarios**:

1. **US2-AS1** — **Given** the new screens and the acceptance scenarios of spec 005, **When**
   each scenario's outcome is checked on the new screens, **Then** each passes under the same ID.
   Wording and layout may differ, but the outcome may not.
2. **US2-AS2** — **Given** a bookmark to any screen of the Rust server, **When** the owner opens
   it on the new server, **Then** the screen that now does that job opens (after sign-in if
   needed).
3. **US2-AS3** — **Given** the status page with 20 machines, **When** the owner opens it, **Then**
   it is shown in under 2 seconds, as spec 005 requires.

---

### User Story 3 - Bench records come across whole (Priority: P2)

The owner moves a bench database recorded by the Rust server to the new server with one
documented step. Nothing is
lost: shops, machines, plugs, accounts, readings, events, owner logins and the change history all
come across. The change history still verifies, and stored vendor passwords still work without
being typed again.

**Why this priority**: no shop runs the Rust server, so only bench recordings are at stake. It
still proves the new server reads the same records and continues the same change history
(Principle II), which a shop going live later depends on.

**Independent Test**: take a copy of a database recorded by the Rust server, migrate it, and
compare record counts, a checksum of every record, and the change-history verification result.

**Acceptance Scenarios**:

1. **US3-AS1** — **Given** a database recorded by the Rust server, **When** it is migrated,
   **Then** every table holds the same number of records with identical values, and a report
   lists the counts for each.
2. **US3-AS2** — **Given** the migrated database, **When** the system page checks the change
   history, **Then** it verifies with no break, and the first entry written by the new server
   chains onto the last entry written by the old one.
3. **US3-AS3** — **Given** the migrated database and the same master key, **When** the new server
   polls a plug, **Then** it signs in with the stored vendor password without the owner
   re-entering it.
4. **US3-AS4** — **Given** the migrated database, **When** the owner signs in with their existing
   password, **Then** sign-in succeeds.
5. **US3-AS5** — **Given** a database whose change history has been tampered with, **When**
   migration is attempted, **Then** it stops before changing anything and reports where the chain
   breaks.

---

### User Story 4 - One production stack again (Priority: P3)

Once parity is shown, the Rust server is removed and 003 POS sales is planned for the new server.

**Why this priority**: two stacks double the security and upkeep surface (Principle I
rationale). This only matters once the first three stories hold.

**Independent Test**: read the parity report, then check that the repository builds and tests
with no Rust crates in it.

**Acceptance Scenarios**:

1. **US4-AS1** — **Given** the rewrite, **When** the parity report is produced, **Then** it lists
   every acceptance ID of specs 001 and 005 with a passing test on the new server, and none
   missing.
2. **US4-AS2** — **Given** a complete parity report approved by the owner, **When** the Rust
   crates are removed, **Then** the full test suite still passes, and the README describes only
   the new server.

### Edge Cases

- The migration runs while the old server is still running: it refuses and says to stop the old
  server first.
- The master key file is missing or wrong: migration stops before changing anything; no vendor
  password is ever lost or re-encrypted with a different key.
- The database is larger than the free disk space needed for a migrated copy: migration refuses
  up front and says how much space is needed.
- Power is lost mid-migration: the original database is untouched and the migration can be run
  again from the start.
- A behaviour of the Rust server is found that spec 001 or 005 does not describe: it is written
  into the parity report and decided by the owner, not silently kept or dropped.
- The Rust server has an open gap at shutdown: the migrated gap stays open and is closed by the
  new server when readings resume, as one gap.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The new server MUST meet every functional requirement and acceptance scenario of
  spec 001 (metering core) and spec 005 (owner admin UI).
- **FR-002**: Every acceptance ID in specs 001 and 005 MUST have an automated test on the new
  server, named after that ID.
- **FR-003**: Every screen address of the Rust server MUST open the new screen that does that
  job, directly or by redirect.
- **FR-003a**: The screens MUST be redesigned. Spec 005's functional requirements (FR-001 …
  FR-022: offline assets, 360 px, keyboard and screen-reader use, plain-word causes, shop time
  zone, double-submit protection, reasons shown next to the refused field) apply to the new
  design unchanged.
- **FR-003b**: The owner MUST approve the redesigned screens before they are built, and the
  approved design MUST be what ships.
- **FR-004**: The new server MUST keep the append-only and hash-chained change history rules of
  Principle II. Records that the store refuses to update or delete on the Rust server MUST also be
  refused on the new server, including writes made directly to the store.
- **FR-005**: The new server MUST run inside the shop network with no internet connection,
  including installation from a prepared package.
- **FR-006**: The new server MUST keep the security constraints of the constitution: no stored
  secret in any response, log or error; vendor passwords encrypted with a key kept outside the
  store; localhost-only until an owner exists; individual logins.
- **FR-007**: A one-step migration MUST copy a Rust-server database into the new server's store
  with every record unchanged, and MUST leave the original database untouched.
- **FR-008**: The migration MUST verify the change history before and after copying, and MUST
  refuse to proceed on a broken chain.
- **FR-009**: The new server MUST continue the existing change history, so one verification runs
  across entries written by both servers.
- **FR-010**: Vendor passwords and owner passwords from the Rust server MUST keep working without
  being re-entered.
- **FR-011**: The new server MUST refuse to poll when another server (old or new) already polls
  the same data.
- **FR-012**: A parity report MUST list every acceptance ID of specs 001 and 005 with its test
  result on the new server, plus every undescribed behaviour found and the owner's decision on it.
- **FR-013**: The Rust crates MUST NOT gain new features during the rewrite, and MUST be removed
  once the owner approves the parity report.
- **FR-014**: Spec 003 POS sales MUST be re-planned against the new server before any of it is
  implemented, and that plan MUST pass the constitution check.

### Key Entities

- **Parity report**: each acceptance ID of specs 001 and 005, its test on the new server and the
  result, plus undescribed behaviours with the owner's decision.
- **Migration run**: source database, time, record counts per table before and after, change
  history verification before and after, result.

All entities of specs 001 and 005 (shop, owner, machine, vendor account, plug, assignment,
reading, witness event, change history entry) carry over unchanged.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the acceptance IDs in specs 001 and 005 pass on the new server.
- **SC-001a**: The owner completes the spec 005 first-run walk-through (setup to a recording
  plug) on the new screens on a phone in under 10 minutes, without help.
- **SC-002**: A migrated database has the same number of records in every table as the source,
  with zero differing values, and its change history verifies.
- **SC-003**: Over one hour on the same plug, the new server records at least as many seconds of
  readings as the old one did.
- **SC-004**: The status page for 20 machines opens in under 2 seconds on the shop server.
- **SC-005**: After removal, the repository contains one production stack, and its full test suite
  passes.

## Assumptions

- The screens are a full redesign (owner's decision, 2026-12-04). Behaviour, rules and
  accessibility stay as spec 005 defines them. Layout, navigation, wording and look are new,
  approved by the owner before they are built (FR-003b). The same UI foundation will serve the
  attendant screens of 003.
- Owners sign in again after a migration. Sessions do not carry over, but passwords do.
- The master key file carries over as-is, and the new server reads it from the same kind of
  location outside the store.
- Only the Tapo P110M device type is in scope, as in spec 001.
- Cycle detection (002), POS sales (003) and reconciliation (004) are out of scope. 003 is only
  re-planned (FR-014).
- The shop server machine can run the new server's runtime offline. Choosing and packaging that
  runtime is decided in the plan.
- No shop runs the Rust server today; the first shop goes live on the new server. There is no
  live switch-over and no switch-back.
