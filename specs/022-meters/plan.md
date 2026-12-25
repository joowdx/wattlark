# Implementation Plan: Meters Instead of Plugs, With or Without an Account

**Branch**: `master` | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/022-meters/spec.md`

## Summary

Everything that measures a machine is called a meter, on the screen and in the program. A meter says itself what it is
and what sign-in it needs. Shelly meters work beside Tapo, and one meter can measure several machines.

- **First the name, then the rest.** The renaming is a step of its own. All figures of a filled shop are written down
  before it and compared after it.
- **A meter has channels.** The meter has the address and the sign-in, and a channel has the readings, the cycles and
  the machine. A Tapo has one channel, so there is one way for all.
- **Finding needs no password.** Tapo and Shelly both tell their model without one. The sign-in is asked for the meter
  that is added, and is tried before anything is saved.
- **A maker is one folder.** Names, kinds, sign-in and models come from its driver, and the pages show what it says.
- **A Shelly is only read.** Its driver knows two requests, and neither can switch or change anything.

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0 (two comments and
the version).

**Primary Dependencies**: `socket2`, which is in the build already, is named as a direct one. Nothing else is new.

**Storage**: SQLite; migrations edited in place: one new table, two renamed, six changed. No new files.

**Testing**: `cargo test` (driver contract against simulated meters, recorder, HTTP, browser with axe), vitest, Gradle
unit tests. Recorded loads are played through a simulated Tapo and a simulated Shelly.

**Target Platform**: Shop PC on the shop network. Tapo and Shelly meters on it, without the internet.

**Project Type**: Web application with a mobile client. App version 9 has the new picture at its sign-in and nothing
else, and version 8 still works.

**Performance Goals**: One reading a second of each meter, at least 99% of seconds stored. A scan takes 5 seconds. An
address is answered within 5 seconds. 20 meters as in 001.

**Constraints**: Works offline. Never switches a meter. No `src` Rust file over 300 lines. Saves through
`support::transaction`. From 360 px wide up; targets of 44 px.

**Scale/Scope**: One shop, about 20 meters, up to 3 channels each; 35 scenarios; about 300 files touched by the name.

No open clarifications. One thing can only be known by trying: whether the owner's network passes mDNS on (research R7).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 4.0.0.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | All in the server. One task reads a meter, whatever number of channels it has | Pass |
| II. Append-only, tamper-evident | Readings, cycles, events and history keep their rules under new names. Server clock only | Pass |
| III. Machines are the witness | Losses of a meter and of a channel are recorded with their cause. A free channel is no loss | Pass |
| IV. Adapters and profiles | Shelly is an adapter behind the same interface, chosen by stored data. Pages get names from the registry | Pass |
| V. Test-first | 35 scenarios, each with a test named after it. Recorded loads through both makers | Pass (planned) |
| VI. Shop-local, multi-shop | Read on the shop's network only. Every new row has its shop | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | A meter's password is sealed as an account's. Found by MAC address. Only private addresses are asked | Pass |

**Post-design re-check (after Phase 1)**: Pass, no deviation. Four points looked at again:

- The constitution says "plug" where it means any meter. Its words change with this feature, as version 4.0.1, and no
  rule does (research R19).
- A Shelly without a password can be switched by anyone on the network (principle III). The server cannot prevent that,
  so its details say so, and a switched off channel is recorded as before.
- The sign-in over HTTP is a digest: the password itself is never sent (Security). It is read to memory only for the
  meter it belongs to, as for Tapo.
- Models that nobody tried are offered (principle V). Each is tested with a simulated meter made from its maker's
  documentation, and the page says "Not tried yet".

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Reaching a meter, following its losses, following a channel and counting cycles are four parts |
| Open/closed | A new maker is a folder and a line in `app.rs`. A new model is a row in its list |
| Liskov | Tapo, Shelly and the simulated meter pass the same tests |
| Interface segregation | Reading a meter and finding meters are two interfaces |
| Dependency inversion | Actions and the recorder know the interfaces only; the clock and the network are given to them |
| No needless layers | No table of models, no trait for each sign-in, no separate way for one channel |

## Project Structure

### Documentation (this feature)

```text
specs/022-meters/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── meter-driver.md
│   ├── http.md
│   └── owner-web.md
├── checklists/requirements.md
└── tasks.md                    # by /speckit-tasks
```

### Source Code (repository root)

"Renamed" means the same file under the new name, as `plugs.rs` to `meters.rs`.

```text
database/migrations/                     # edited: shop, readings, events, rules, cycles, index
src/
├── app.rs                               # edited: registers tapo and shelly, or simulated meters on a check server
├── config/wattlark.rs                   # edited: WATTLARK_SIMULATED
├── models/
│   ├── meter.rs                         # renamed from plug.rs; own password
│   ├── meter_channel.rs                 # new
│   ├── fitting.rs                       # renamed from assignment.rs
│   └── event, reading, reading_minute, cycle, reconciliation, account      # edited
├── actions/
│   ├── meters, meter_scans, meter_registrations, meter_enablements,
│   │   meter_states, machine_channels   # renamed; scans and registrations written anew
│   ├── sign_ins.rs                      # new: tries a sign-in and says what the meter is
│   ├── meter_passwords.rs               # new
│   ├── accounts.rs                      # edited: made with a meter; a new password is tried
│   └── rebuild/                         # edited: carried; new: old_names
├── services/
│   ├── meter_driver.rs, meter_finder.rs # new: the interfaces; the old two go when nobody uses them
│   ├── drivers.rs                       # edited: the registry of models, makers and finders
│   ├── recorder/                        # edited: poller, witness, rules, rediscovery; new: channels
│   ├── cycles/, live_feed.rs, retention.rs                         # edited: by channel
│   └── scans.rs                         # edited
├── support/
│   ├── lan_http.rs                      # moved from tplink/http.rs; GET and headers
│   ├── tplink/                          # edited: driver, models; finder from lan_scanner.rs
│   ├── shelly/                          # new: driver, digest, status, models, finder
│   └── fake/                            # edited: channels, sign-ins, "simulated"; new: check_meters
└── http/
    ├── handlers/, handlers/api/         # renamed; new: meter_passwords, meter_channels
    ├── requests/, resources/            # renamed and edited; labels
    └── routes in src/routes/{web,api}.rs                           # edited
resources/js/
├── pages/                               # Meters (from Plugs); edited: Machines, Status, Events, Shops
├── components/
│   ├── MeterRow, MeterDetails, MeterPicture, AddMeter, FoundMeters, MeterSignIn, MeterChannels,
│   │   SupportedMeters, FitMeter, MetersWithoutMachine             # new or renamed
│   ├── AccountPassword → MeterPassword                             # edited
│   └── PlugAccounts, PlugByHand, ScanPlugs                         # removed
├── hooks/useLiveShop.ts                 # edited: by channel
├── lib/                                 # edited: routes, fixes, setup, labels
└── types/                               # edited
resources/pictures/                      # edited: the page meters and its gauge, for the site and the app
android/                                 # edited: two comments, version 9
tests/
├── f022_*.rs, f022_common/              # new
├── contract_meter_driver.rs             # renamed; three drivers
├── shelly_meter/                        # new: a simulated Shelly that speaks HTTP and digest
├── fixtures/figures_before_022.json     # new, written before the renaming
├── fixtures/shelly/*.json               # new: answers by the documentation and from the owner's model
└── parity.rs                            # edited: 022
README.md, PRODUCT.md, .specify/memory/constitution.md               # edited: words
```

**Structure Decision**: The existing server, web and Android projects. Each maker keeps a folder of its own in
`src/support`, and what both need to talk over the network lies beside them.

## Order of Work

021 is built first (research R20). After each step all tests pass and it is committed.

1. **Figures before**: the filled shop, its figures in a file, and the test that compares them.
2. **The name**: tables, code, routes, tests and words. No behaviour changes. Then the rebuild learns the old names, and
   the constitution gets its words.
3. **The base**: channels, one for each meter; the new interfaces with Tapo and the simulated meter; a check server with
   simulated meters; the recorder by channel, tested with one, two and three. Nothing changes on any screen but the
   word.
4. **US1, the page**: only meters, details with the account inside, new password, pictures by kind.
5. **US2, adding**: finding without a sign-in, an address, trying the sign-in, the new form. The old ways to add go.
6. **US3, Shelly**: the simulated Shelly, driver and finder, recorded loads. Then the owner's own, with the owner, and a
   day of reading.
7. **US4, several channels**: adding, fitting, Status, disabling, the other models.
8. **The whole**: the search for "plug", the search for passwords, 20 meters, steps by hand.

Steps 1 to 5 are useful without a Shelly, and 6 without 7.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001 | owner-web "Words elsewhere"; research R19 |
| FR-002 | research R1; data-model "Names" |
| FR-003 | research R2, R18 |
| FR-004 | owner-web "Setup, tab Meters"; meter-driver `kind` |
| FR-005, FR-006, FR-007 | owner-web "Setup, tab Meters", "Details of a meter" |
| FR-008 | meter-driver `sign_in` of a model; research R4 |
| FR-009 | owner-web "The chosen meter" |
| FR-010 | owner-web "New password"; research R5 |
| FR-011 | research R6; data-model "Rules on save" |
| FR-012 | research R5; data-model `meters`, "Change history" |
| FR-013 | research R10, R17; owner-web "Status" |
| FR-014 | research R7, R9, R11, R15; meter-driver "Shelly" |
| FR-015 | research R3, R12; meter-driver |
| FR-016 | research R9; meter-driver rule 8 |
| FR-017 | research R9 |
| FR-018 | research R7; http `POST …/scan` |
| FR-019 | research R15; owner-web "Looking" |
| FR-020 | data-model `meter_channels`, `machine_channels` |
| FR-021 | research R12; data-model "States" |
| FR-022 | data-model `machine_channels`, "Change history" |
| FR-023 | research R3, R17; data-model `events` |
| FR-024 | owner-web "Details of a meter", "Machines" |
| FR-025 | research R4; meter-driver |
| FR-026 | research R8, R16; owner-web "Looking" |
| FR-027 | research R6, R8 |
| FR-028 | meter-driver `maker()`, `app()`, `name`; http `driver` |
| FR-029 | owner-web "Looking" |

| Success criteria | Proved by |
|---|---|
| SC-001, SC-008 | tests that search every text, answer, export, history and log |
| SC-002, SC-009 | a person with a clock (quickstart) |
| SC-003, SC-004 | a day with the owner's Shelly (quickstart) |
| SC-005 | the recorded loads through both simulated makers |
| SC-006 | the recorded loads on 2 and 3 channels at the same time |
| SC-007 | the figures written before the renaming |

## Complexity Tracking

No deviation from the constitution to justify.
