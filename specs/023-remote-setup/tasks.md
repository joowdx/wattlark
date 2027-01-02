# Tasks: First-Time Setup from Another Machine

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/setup.md](contracts/setup.md), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f023_asN_M_…` or `f023_scNNN_…`, in `tests/f023_*.rs` and `tests/browser_setup.rs`.
- Vitest: the title starts with `f023 ASN-M`, in `resources/js/__tests__/setup.test.tsx`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill), `testing-laravel-rust-apps` before the
  first test, and `inertia-frontend` before the page.
- **The code comes before the network.** Setup stays limited to the server machine until it asks for the code, so US2 is built before
  US1 (both P1). No commit may have setup open to the network without the code.
- The code never appears in a log record, session, history entry, page or answer (research R3, R4). A failed test may not print a real one.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`). Every control on the page is a shadcn component. Words are those of
  the contract.
- Check servers have their own data and ports. Never ports 8720, 8721 and 8730, or the shop's `data/`.
- **Expected red**: after T002 the parity check lists the 023 IDs that are not built yet. Nothing else may be red at a checkpoint.
- Every commit leaves a working site and has only this feature's files in it. Commit at each checkpoint.

## Phase 1: Setup

- [x] T001 Make the worktree `.claude/worktrees/023-remote-setup` with branch `023-remote-setup` from `master`, with its own build folder for
  test runs (`CARGO_BUILD_BUILD_DIR=$PWD/target/own-build`), and write down what is red before this feature
- [x] T002 Add `("023", "023")` to `SPECS` in `src/support/parity.rs`, SC-001 and SC-005 to its `OWNER_GATES` (quickstart, "The owner's
  check" and "Documents"), and the 023 check in `tests/parity.rs`. Needs T001

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational

**Purpose**: the code as a thing of its own; nothing uses it yet.

- [x] T003 [P] Create `src/support/typed_code.rs` with the alphabet, a function that makes a code and `normalise`, moved with its unit test
  from `src/actions/enrolments.rs`, which then uses it. The rules are `Setup code.Value` and `Setup code.Typed value` in `data-model.md`. Add a unit
  test that a made code has the shown form and normalises to itself without the dash. Tablet enrolment behaves as before
- [x] T004 Create `src/services/setup_code.rs` and export it in `src/services/mod.rs`: `SetupCode`, empty by default, made from a known code for
  tests, `issue()` that replaces the code and returns the new one, and `matches(typed)`. It keeps what `Setup code.Kept` in `data-model.md` allows. Unit tests
  first: empty matches nothing, not even an empty text; a second `issue()` ends the first code. Needs T003
- [x] T005 [P] Move `throttled_as_refusal` from `src/http/handlers/sessions.rs` to `src/actions/refusal.rs`, so that setup can use it too
  (research R6). Sign-in behaves as before

**Checkpoint**: everything that was green is green.

## Phase 3: User Story 2 - Only Someone with SSH Access Can Become the Owner (Priority: P1)

**Goal**: setup needs the code that the server prints. It is still limited to the server machine.

**Independent Test**: start the program without an owner, read the code in its output, and try setup with no code, a wrong one and the right one.

### Tests first

- [x] T006 [P] [US2] `tests/f023_setup_code.rs`, over HTTP for the page and the API, from loopback addresses: `f023_as2_2_…` no code and a wrong code
  make no account and answer `bad_setup_code` under `setup_code`, with the contract's text; small letters, spaces, a dash and O for 0
  are accepted. `f023_as2_3_…` after 5 wrong codes the right one is refused with `rate_limited`, page and API count together, another address is not affected, and
  a minute later (`app.travel`) it works. `a_server_that_made_no_code_accepts_none`. Also the order of the contract's
  table up to 5, with the page's one difference, and that neither the code nor what was typed is in an answer, the `sessions` table or the history entry (FR-004)
- [x] T007 [P] [US2] `tests/f023_setup_code_output.rs` runs the real program (`CARGO_BIN_EXE_wattlark`) in a folder of its own, on a free
  port, with `WATTLARK_TLS_PORT=0`, and stops it afterwards also when a test fails. `f023_as2_1_…` the output has the code and says it belongs on the setup page, also
  with `LOG_LEVEL=off`. The output goes to a file, as with launchd: `f023_as2_5_…` read again later,
  it still has the code that works, and after a restart the last code in it is the new one. `f023_as2_4_…` a second start prints another code; the old one is refused, the new one makes the account.
  `f023_as2_6_…` the next start, with an owner, prints none; nor does `migrate`
- [x] T008 [P] [US2] `resources/js/__tests__/setup.test.tsx`: `f023 AS2-2` the refusal stands under the Setup code field, and the hint
  says where the code is found

### Implementation

- [x] T009 [US2] `src/actions/setup.rs`: `complete`, with the owner check, the throttle and the code before `create_owner`, in the order of
  research R5 and with the limit of `data-model.md`, "Wrong codes". `create_owner` stays as it is. Needs T004, T005, T006
- [x] T010 [US2] `src/http/requests/setup.rs`: `setup_code`, optional, so that a missing one is refused as a wrong one. `src/http/handlers/setup.rs` and
  `src/http/handlers/api/setup.rs` call `complete`. `src/app.rs` registers `SetupCode` and adds `setup_code` to `errors.dont_flash`
  (research R4). Needs T009
- [x] T011 [US2] `src/app.rs`: in `booted`, for `serve` and after the profile sync, make and print the code when no user exists (research R1, R3).
  The text is the contract's and stands in `src/services/setup_code.rs`. Needs T004, T007
- [x] T012 [US2] `resources/js/pages/Setup.tsx`: the Setup code field first, with its hint, `autoComplete="off"` and no spelling check;
  it keeps its value after a refusal. Needs T008
- [x] T013 [US2] Give the present tests a known code: swap `SetupCode` in `tests/f001_api_common/mod.rs` and send it in its `setup`; the same in
  `tests/f001_api_guards.rs`, `tests/f005_setup_and_session.rs` and `tests/f005_server_validation.rs`; fill `#setup-code` in the three
  setups of `tests/browser_setup.rs`. Needs T010, T012

**Checkpoint**: setup works on the server machine, with the code only. The parity check lists only IDs of US1 and US3.

## Phase 4: User Story 1 - The Owner Sets Up the Mini PC from a Laptop (Priority: P1)

**Goal**: the same form and result on every machine.

**Independent Test**: from another address, with the code: open the form, make the owner, arrive at the first signed-in page.

### Tests first

- [x] T014 [P] [US1] `tests/f023_setup_from_another_machine.rs`, from a LAN address: `f023_as1_1_…` an owner page leads to `Setup`. `f023_as1_2_…` the right
  code makes the owner and signs in, by page and API. `f023_as1_3_…` different passwords and a broken rule say what to correct, make no
  account, do not count as wrong codes, and the same code works afterwards. `f023_as1_4_…` loopback gives the same answers.
  `f023_sc004_…` no request without the right code makes an account, from either address. With a broken change history setup is refused from
  the LAN address too, with the right code (Edge Cases)
- [x] T015 [P] [US1] `resources/js/__tests__/setup.test.tsx`: `f023 AS1-1` the four fields in the contract's order, and `f023 AS1-5` no words about the
  server machine; `resources/js/__tests__/shop-icon.test.tsx` renders `Setup` without a prop
- [x] T016 [P] [US1] `tests/browser_setup.rs`: in the browser, after different passwords the code is still in its field (AS1-3)
  and the passwords are empty; checked in `f005_as1_1_…`, which already makes that mistake. `tests/browser_a11y.rs` covers the longer form at its present widths; correct it only if it fails
- [x] T017 [P] [US1] Change the tests that expect the old rule: `f005_as1_1_the_server_machine_gets_the_setup_form` loses the prop;
  `f005_as1_2_…` becomes "another machine gets the same form"; `setup_only_from_loopback` in `tests/f001_api_auth.rs` and
  `setup_is_refused_from_another_machine` in `tests/f001_api_guards.rs` expect the code instead of the address; `tests/f010_tls.rs` proves the tablet's
  address by the throttle, with fields that pass the rules (research R10)

### Implementation

- [x] T018 [US1] Take `loopback_only` out of `src/routes/web.rs` and `src/routes/api.rs`; delete `src/http/middleware/loopback.rs` and its export in
  `src/http/middleware/mod.rs`; drop the `loopback` prop in `src/http/handlers/setup.rs`, `not_local` in `src/http/resources/labels/mod.rs`,
  and the comments about it in the setup handlers and `src/actions/setup.rs`. Needs T013, T014, T017
- [x] T019 [US1] `resources/js/pages/Setup.tsx`: remove the prop and the explanation. Needs T015, T018

**Checkpoint**: an owner can be made from another machine. The parity check lists only IDs of US3.

## Phase 5: User Story 3 - Setup Closes for Good Once There Is an Owner (Priority: P1)

**Goal**: one owner, and whoever comes too late learns why.

**Independent Test**: finish setup, then try the page and a request from a second machine and from the server machine.

### Tests first

- [x] T020 [P] [US3] `tests/f023_setup_from_another_machine.rs`: `f023_as3_1_…` `GET /setup` leads to sign-in from both addresses. `f023_as3_2_…` and
  `f023_sc003_…` a request with the right, a wrong and no code is refused with `already_set_up`, and the account and history stay as they were.
  `f023_as3_3_…` a form sent too late ends on the sign-in page with "The owner is already set up. Sign in instead."
  `f023_sc002_…` 20 requests at once from different addresses with the right code: one `201`, 19 `409 already_set_up`, one user, one history entry
- [x] T021 [US3] The same file, `tests/f023_setup_from_another_machine.rs`: `f023_as3_4_…` every registered route except setup, asked from a LAN address without an owner, leads to setup, asks for
  a sign-in or refuses; only `/up` and `/api/health` answer, without shop data (FR-005). A route added later must be covered by itself

### Implementation

- [x] T022 [US3] `src/http/middleware/setup.rs`: `setup_pending` refuses anything but `GET` and `HEAD` with `already_set_up`. `src/http/web_errors.rs`:
  that refusal goes to the sign-in page with its message (research R7). Needs T020

**Checkpoint**: the parity check is green.

## Phase 6: Documents and Final Checks

- [x] T023 [P] `specs/001-metering-core`: `spec.md` FR-028, the setup row of `contracts/http-api.md`, section 1 of `quickstart.md`
- [x] T024 [P] `specs/005-owner-admin-ui`: `spec.md` US1, AS1-1, AS1-2, FR-002 and FR-020, `contracts/ui-routes.md`, `quickstart.md`
- [x] T025 [P] `specs/007-laravel-rust`: `spec.md` FR-006, `contracts/compat.md` §5 and §6, `contracts/ui-pages.md`, `contracts/cli.md`, and the
  setup rows of `test-map.md` with the new test names
- [x] T026 [P] `PRODUCT.md`, "First run". `README.md`, "Docker" and "Using the screens": start over SSH, read the code (`docker compose logs wattlark`,
  `journalctl -u wattlark`, or launchd's log file), open the server's IP address on another machine. The comments in `compose.yaml`, `.env.example`,
  `build/systemd/wattlark.service` and `build/launchd/com.wattlark.serve.plist`
- [x] T027 Run the search of `specs/023-remote-setup/quickstart.md`, "Documents", and correct what it still finds about setup (SC-005). Needs T018,
  T023 to T026
- [x] T028 Run once, side by side where they do not share a build: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`, and
  `npm run types`, `lint`, `format:check`, `test` and `build`. Needs T001 to T027
- [X] T029 Do "By hand, on one computer" of `specs/023-remote-setup/quickstart.md`, with steps 3 to 5 on another device. Needs T028
  Done on 2026-12-26 on one computer: the form at its network address, the form sent at `127.0.0.1`. Left: steps 3 to 5 on
  another device; T030 covers them
- [ ] T030 The owner's check of `specs/023-remote-setup/quickstart.md` on the mini PC (SC-001). **The owner's**

## Dependencies

```text
Phase 1 → Phase 2 → US2 (T006–T013) → US1 (T014–T019) → US3 (T020–T022) → T027 → T028 → T029 → T030
                                              T023–T026 any time after Phase 2 ┘
```

- **US2 before US1**: otherwise anyone on the network could take the server in between.
- **US3 after US1**: its tests ask from another machine.

## Parallel Work

- Phase 2: T003 beside T005.
- US2: T006, T007 and T008 together; then the server (T009 to T011) beside the page (T012).
- US1: T014 to T017 together, each in its own files.
- US3: nothing; T020 and T021 are in one file.
- Documents: T023 to T026 together, beside US1 and US3.

## Implementation Strategy

The smallest useful version is Phases 1 to 4: US2 and US1 together let the owner set up a mini PC safely. The database check already
allows only one owner by then; US3 adds the message for the late one and the proofs. It is one branch and one merge.
