# Feature Specification: Laravel Rewrite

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

## User Scenarios & Testing *(mandatory)*

The owner should notice nothing except a short, recorded pause in metering while the server is
switched. Everything specs 001 and 005 promise keeps holding, and the shop's records come across
whole.

### User Story 1 - The plugs keep recording (Priority: P1)

After the switch, every enabled plug is polled and recorded as before. Every gap is recorded with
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

### User Story 2 - The owner keeps working on the same screens (Priority: P1)

The owner signs in, manages shops, machines, accounts and plugs, watches live status, reads
events and checks the system page exactly as before, on a phone or a desktop, with no internet.

**Why this priority**: 005 is shipped. The owner has learnt these screens, and phone bookmarks
point at their addresses.

**Independent Test**: every acceptance scenario of spec 005 (US1-AS1 … US6-AS3), including the
browser checks (360 px width, keyboard use, double submit, live regions, accessibility scan),
passes against the new server.

**Acceptance Scenarios**:

1. **US2-AS1** — **Given** the new server and the acceptance scenarios of spec 005, **When** each
   is run against the new server, **Then** each passes under the same ID.
2. **US2-AS2** — **Given** a bookmark to any screen of the Rust server, **When** the owner opens
   it on the new server, **Then** the same screen opens (after sign-in if needed).
3. **US2-AS3** — **Given** the status page with 20 machines, **When** the owner opens it, **Then**
   it is shown in under 2 seconds, as spec 005 requires.

---

### User Story 3 - The shop's records come across whole (Priority: P1)

The owner moves the shop's existing data to the new server with one documented step. Nothing is
lost: shops, machines, plugs, accounts, readings, events, owner logins and the change history all
come across. The change history still verifies, and stored vendor passwords still work without
being typed again.

**Why this priority**: the records are evidence against staff (Principle II). A migration that
drops or rewrites them destroys what the product exists for.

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

### User Story 4 - The switch-over is short, recorded and reversible (Priority: P2)

The owner stops the old server, migrates, and starts the new one. The pause in metering is a
recorded gap with its cause. If the new server misbehaves, the owner can go back to the old one.

**Why this priority**: an unrecorded pause would itself be a witness gap (Principle III).
Being able to go back makes the switch safe to try in a live shop.

**Independent Test**: switch a running bench server over and back, then read the events list.

**Acceptance Scenarios**:

1. **US4-AS1** — **Given** the old server is recording, **When** the owner switches to the new
   one, **Then** each plug's events list shows one gap covering the pause, with cause
   "server switch-over".
2. **US4-AS2** — **Given** the switch is complete, **When** the owner compares the pause with
   the clock, **Then** metering resumed within 10 minutes of the old server stopping.
3. **US4-AS3** — **Given** the new server has run for a while, **When** the owner goes back to
   the old server, **Then** the old server starts on its untouched original database, and the
   switch-back instructions say that records made by the new server in between stay only in the
   new server's database.

---

### User Story 5 - One production stack again (Priority: P3)

Once parity is shown, the Rust server is removed and 003 POS sales is planned for the new server.

**Why this priority**: two stacks double the security and upkeep surface (Principle I
rationale). This only matters once the first four stories hold.

**Independent Test**: read the parity report, then check that the repository builds and tests
with no Rust crates in it.

**Acceptance Scenarios**:

1. **US5-AS1** — **Given** the rewrite, **When** the parity report is produced, **Then** it lists
   every acceptance ID of specs 001 and 005 with a passing test on the new server, and none
   missing.
2. **US5-AS2** — **Given** a complete parity report approved by the owner, **When** the Rust
   crates are removed, **Then** the full test suite still passes, and the README describes only
   the new server.
3. **US5-AS3** — **Given** the Rust crates are removed, **When** the 003 plan is reviewed,
   **Then** it targets the new server and passes the v2.0.0 constitution check.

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
- **FR-003**: The new server MUST serve every screen at the address the Rust server used.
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
- **FR-011**: The pause between the old server stopping and the new server recording MUST be
  recorded as a gap per plug with cause "server switch-over".
- **FR-012**: The new server MUST refuse to poll when another server (old or new) already polls
  the same data.
- **FR-013**: A parity report MUST list every acceptance ID of specs 001 and 005 with its test
  result on the new server, plus every undescribed behaviour found and the owner's decision on it.
- **FR-014**: The Rust crates MUST NOT gain new features during the rewrite, and MUST be removed
  once the owner approves the parity report.
- **FR-015**: Spec 003 POS sales MUST be re-planned against the new server before any of it is
  implemented.

### Key Entities

- **Parity report**: each acceptance ID of specs 001 and 005, its test on the new server and the
  result, plus undescribed behaviours with the owner's decision.
- **Migration run**: source database, time, record counts per table before and after, change
  history verification before and after, result.
- **Switch-over gap**: a witness event per plug, cause "server switch-over", from the old server's
  last reading to the new server's first.

All entities of specs 001 and 005 (shop, owner, machine, vendor account, plug, assignment,
reading, witness event, change history entry) carry over unchanged.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the acceptance IDs in specs 001 and 005 pass on the new server.
- **SC-002**: A migrated database has the same number of records in every table as the source,
  with zero differing values, and its change history verifies.
- **SC-003**: Metering resumes within 10 minutes of the old server stopping.
- **SC-004**: Over one hour on the same plug, the new server records at least as many seconds of
  readings as the old one did.
- **SC-005**: The status page for 20 machines opens in under 2 seconds on the shop server.
- **SC-006**: The owner completes the switch-over from the written instructions alone, without
  help.
- **SC-007**: After removal, the repository contains one production stack, and its full test suite
  passes.

## Assumptions

- Screens may be rebuilt, but addresses, labels, behaviour and accessibility stay as spec 005
  defines them. Visual polish beyond 005 is out of scope.
- Owners sign in again after the switch. Sessions do not carry over, but passwords do.
- The master key file carries over as-is, and the new server reads it from the same kind of
  location outside the store.
- Only the Tapo P110M device type is in scope, as in spec 001.
- Cycle detection (002), POS sales (003) and reconciliation (004) are out of scope. 003 is only
  re-planned (FR-015).
- The shop server machine can run the new server's runtime offline. Choosing and packaging that
  runtime is decided in the plan.
- [NEEDS CLARIFICATION: Is any real shop running the Rust server today with data that must be
  kept, or only bench/test databases? If none, US3 and US4 shrink to a tested tool and
  instructions, with no live switch-over.]
