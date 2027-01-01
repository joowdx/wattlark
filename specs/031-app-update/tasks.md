# Tasks: Update the app from the app

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [contracts/release.md](contracts/release.md),
[quickstart.md](quickstart.md), and the [mock-up](mockups/app.html), accepted by the owner on 2026-12-31.

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f031_asN_M_…` or `f031_scNNN_…` with `#[laravel::test]`, in `tests/f031_*.rs`, each with its `mod` line in
  `tests/all.rs`.
- Vitest: the title starts with `f031 ASN-M`.
- Kotlin: `fun f031_asN_M_…`.

**[P]**: can run beside the tasks around it: other files, and it waits for no open task of its own phase.

**Paths**: `$APP` is `android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is
`android/app/src/test/java/app/wattlark/attendant`, `$DEVICE` is
`android/app/src/androidTest/java/app/wattlark/attendant`.

**Lanes**: after Phase 2 there are three writers: the app (`android`, except `whats-new` and the certificate), the server
with the website (`src`, `resources/js`, `tests`), and the release (`build`, `.github`, `Dockerfile`, `README.md`,
`android/whats-new`, `android/signing-certificate.sha256`). A task that needs another lane says so.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API, and the `inertia-frontend` skill before the page.
- Handlers only map; no new trait on the server; time only from `laravel::now()`. `src` Rust files stay at 300 lines or less.
- What is supported is decided on the server. The app's verdict is one pure function, and nothing else decides about Install.
- No migration. Every web control is a shadcn component. Words are those of the contracts, the look is that of the mock-up.
- The app never tells anyone to remove it. The signing key is never printed and never enters the project.
- Check servers have their own data and ports, never the shop's. Never `connectedDebugAndroidTest` on the tablet, never
  `adb shell monkey`, never change a setting of a device.
- At a checkpoint run only the tests of what changed, then commit. Everything runs once, in Phase 6.
- **Expected red**: after T002 the parity check lists the 031 IDs that are not built yet.

## Phase 1: Setup

- [x] T001 Make the worktree `.claude/worktrees/031-app-update` with branch `031-app-update` from `master`
- [x] T002 [P] Add `("031", "031")` to `SPECS` in `src/support/parity/lists.rs`; SC-001, SC-004 and SC-005 to its
  `OWNER_GATES` (quickstart "On the shop's tablet", "The owner's checks"); and the 031 checks in `tests/parity.rs`
- [x] T003 Try Android's installer with a small app of its own name that updates itself (quickstart "First"): does it end with
  Open, does Open start the new version, what does allowing installs do to the running app. On an emulator of API 30, 34
  and 37, and on the shop's tablet as soon as it is connected. Write the result under R8 in
  `specs/031-app-update/research.md`; if there is no Open, T021 takes the other way named there. Remove the trial app

**Checkpoint**: it is known how the new version opens.

## Phase 2: Foundational - One Version, and What the Server Says

**Purpose**: the version rule in three places, the app on offer, and the two addresses. Both stories of the app need them.

### Tests first

- [x] T004 [P] `tests/fixtures/app_versions.json`: names with their codes, codes with their names (also `14`), and names that
  are no version, by data-model "Version"
- [x] T005 [P] `tests/f031_app_version.rs` reads that file with `src/support/app_version.rs`;
  `$UNIT/update/AppVersionTest.kt` reads the same file with `$APP/update/AppVersion.kt`
- [x] T006 [P] `tests/f031_app_package.rs`: a good folder; none; each rule of data-model "Description of the app" broken, one
  at a time, gives no offer and a line in the log
- [x] T007 [P] `tests/f031_app_offers.rs`: the answer of `contracts/attendant-api.md`; `f031_as1_4_…` with an app that is
  refused elsewhere, without any token, and with a broken audit chain; no store; nothing about the shop in it; `supported`
  for a code below 14, at 14, at the server's own and above it; the file whole, in a range, another version, no app

### Implementation

- [x] T008 `src/support/app_version.rs`: code of a name and name of a code
- [x] T009 `WATTLARK_APP` in `src/config/wattlark.rs`; `src/services/app_package.rs` reads `app.json` once at start and checks
  data-model `app.json.version`, `app.json.size`, `app.json.sha256`, `app.json.certificate` and `app.json.whats_new`;
  registered in `src/app.rs`
- [x] T010 `api_version` apart from `supported_app` in `src/http/middleware/app_version.rs`, with `is_supported(code)` beside
  `MIN_APP_VERSION`; `src/http/handlers/api/attendant/app_offers.rs` and `app_packages.rs`; both routes in
  `src/routes/api.rs`, outside `supported_app`. `newest_release` is null until T027
- [x] T011 [P] The version in `android/app/build.gradle.kts` from `Cargo.toml`, with a check of the examples of T004; the
  setting `wattlark.versionCode` of `android/scripts/update-check.sh` becomes `wattlark.version`; the version becomes 0.4.0
  in `Cargo.toml` and `Cargo.lock`
- [x] T012 [P] `build/app-package.sh` with its test `tests/f031_app_script.rs`: makes `build/app/` from a signed file, the words
  of `android/whats-new/<version>.txt` and `android/signing-certificate.sha256`; stops at a wrong key, version or package, at
  missing or too long words, at x86 parts and above 200 MB. `build/app/` in `.gitignore`, except its marker

**Checkpoint**: a server started with `WATTLARK_APP` hands out the app that was just built.

## Phase 3: User Stories 1 and 2 - The Button, and the Server First (Priority: P1) 🎯 MVP

**Goal**: an update with a tap on Install, only when the server says that it supports it. The two stories are one phase,
because one function decides both.

**Independent test**: US1: a server with a newer app; update with the button and compare before and after. US2: a server that
knows a newer release than its own; every way to the update shows the warning and none downloads.

### Tests first

- [x] T013 [P] [US2] `$UNIT/update/VerdictTest.kt`: `f031_sc002_…` every combination of older, equal and newer app, server and
  release with yes, no, no answer and nonsense; one test for each row of data-model "Verdict" (`f031_as1_3`, `as2_1`,
  `as2_2`, `as2_4`, `as2_5`)
- [x] T014 [P] [US1] `$UNIT/update/UpdateDownloadTest.kt` with a mock server: whole, cut off, changed, larger than said, too
  little room, cancelled; the file is gone after each failure
- [x] T015 [P] [US1] `$UNIT/update/PackageCheckTest.kt`: another app, another key, not newer, whole; on what was read from the
  file, so that it runs without a device
- [x] T016 [P] [US1] `$UNIT/update/AppUpdateTest.kt`: each arrow of data-model "Installing", with `f031_as1_5`, `f031_as1_6`,
  `f031_as2_3` (the server changes before the download, and after it); by itself at most once in 24 hours, a clock set back,
  Later, another version after Later, another server
- [x] T017 [P] [US1] Screen tests in `$DEVICE/ui/update/` and `$DEVICE/ui/settings/`: each state of `contracts/app-ui.md` with its
  words and buttons, at 100 % and 200 % text; `f031_as1_1`, `as1_4`, `as1_7`, `as1_8`; no Install in AS2-1; the bar opens
  App update only when the app is too old. Changed tests of 010 and 013 keep their IDs

### Implementation

- [x] T018 [US2] `$APP/update/AppVersion.kt` and `Verdict.kt`; the answer in `$APP/api/`, with `GET app`; a 404 on it is a
  server too old to say
- [x] T019 [US1] `$APP/update/UpdateStore.kt`: data-model `update.checked_at`, `update.offer`, `update.later_until` and
  `update.wanted`; cleared at another server and at the first start of a new version
- [x] T020 [US1] `$APP/update/UpdateDownload.kt` over the pinned connection with its own limits, SHA-256 on the way, into the
  app's private folder; `$APP/update/PackageCheck.kt` asks Android for both forms of the certificates (R7)
- [x] T021 [US1] `$APP/update/AndroidInstaller.kt` as an interface with its one Android form (R8): may install, open the
  setting, hand over the file; `REQUEST_INSTALL_PACKAGES` and the `FileProvider` in `AndroidManifest.xml`,
  `res/xml/update_files.xml`. After T003
- [x] T022 [US1] `$APP/update/AppUpdate.kt` holds the state in the container, so leaving the page does not stop a download; a
  check at a contact in `AppContainer.kt`; `unfinishedSale` also covers what is picked in Add to order in `ui/queue/`
- [x] T023 [US1] `$APP/ui/update/`: the page App update, the banner, the dot; strings in `res/values/strings.xml`
- [x] T024 [US1] `$APP/ui/settings/`: Settings; Highlight and Change PIN move there from `ui/components/AccountSheet.kt` and
  `ui/home/HomeAccountSheet.kt`
- [x] T025 [US1] Open App update from everywhere: over everything in `AttendantApp.kt`; the bar in `ui/offline/`, sign-in in
  `ui/signin/` with the version at the bottom, the lock in `ui/lock/`, enrolment in `ui/enrol/` with the scanned address; the
  banner in `ui/sale/`

**Checkpoint**: an emulator updates itself from a check server, and shows the warning when the server knows a newer release.

## Phase 4: User Story 3 - The Owner Sees What Is Behind (Priority: P2)

**Goal**: Devices shows each version, who can update, and which release is out.

**Independent test**: three devices with different versions and a known newer release.

- [x] T026 [P] [US3] `tests/f031_releases.rs`: a newer release, the same, an older one, an error, no internet, nonsense; asked once
  in a day, also after a restart; nothing about the shop in the request; `f031_as3_3_…`
- [x] T027 [US3] `src/services/releases.rs` with data-model `releases.asked` and `releases.newest`, its tick in `src/app.rs` (R11);
  `newest_release` in `app_offers.rs`
- [x] T028 [P] [US3] `tests/f031_devices.rs`: the fields of `contracts/owner-web.md`, `f031_as3_1_…` and `f031_as3_2_…`, also for a
  device that was turned off, one never heard, and a server without an app
- [x] T029 [US3] `src/http/handlers/phones.rs` and `src/http/resources/phones.rs`: `app_name`, `update_ready`, `newest_release`,
  `server_version`
- [x] T030 [P] [US3] `resources/js/__tests__/phones.test.tsx`: `f031 AS3-1`, `AS3-2`, `AS3-3`
- [x] T031 [US3] The badges and the Alert in `resources/js/pages/Phones.tsx`, types in `resources/js/types/index.ts`

**Checkpoint**: Devices looks right with and without a newer release.

## Phase 5: The Release

**Goal**: a tag publishes the server with its app, or nothing (FR-008, FR-018, FR-019).

- [x] T032 [P] `android/app/build.gradle.kts`: signing for `release` from the environment only, ARM parts only
- [x] T033 [P] `android/signing-certificate.sha256`; `android/whats-new/0.4.0.txt` in words for the people in the shop
- [x] T034 `.github/workflows/image.yml`: app, then image, then release, as `contracts/release.md` says; `edge` without an app
- [x] T035 `Dockerfile`, `.dockerignore` and `build/package.sh` copy `build/app/`; `WATTLARK_APP` in the image
- [x] T036 [P] `build/release-key.sh`: the owner runs it; it checks the key against the certificate and stores the secrets in the
  environment `release`, without printing them
- [x] T037 `README.md`: releasing, updating a device with the button, and the last time by cable

**Checkpoint**: the app job's steps, run here with the key of this computer, make an image that offers the app.

## Phase 6: All Checks

- [x] T038 `android/scripts/update-check.sh`: twenty versions through the button on an emulator, some cut off, some with No, some
  with the app closed (`f031_sc003_…`); after each all is the same (quickstart "Twenty updates in a row")
- [x] T039 Everything once: `cargo test`, clippy, fmt, types, lint, vitest, `npm run build`, Gradle lint and unit tests, the screen
  tests on an emulator. `f031_as1_2_…` is part of T038
  2026-12-31: all pass but 91 of the 326 screen tests, none of 031. Most look for a normal space in an amount, which
  a4fe07cd made a non-breaking one; 18 fail on `master` too, cause unknown. Also: 0.3.9 updated itself to 0.4.0 from the
  release image, on an emulator
- [x] T040 Selling during two downloads, about a minute, against the limits of 010 and 013. Measured
  2026-12-31 on the Mac, debug build, downloads without a pause: a sale takes 0.1 s, at most 0.12 s; without them 0.02 s
- [x] T041 One review of the whole diff by a fresh reader; fix what is real
- [ ] T042 The shop's tablet: quickstart "On the shop's tablet"
  2027-01-01, Android 17: steps 1 to 4 pass. 0.3.8 by cable, then 0.3.9 in 48 s with the one-time switch of Android, then the
  release build of 0.4.0 from a server whose outgoing connections were blocked. Enrolment, sign-in, PIN and an open shift
  stayed. Left: step 5, No on Android's question (Update was tapped first); it passed on the emulator (T038)
- [x] T043 Merge into `master`, then remove the worktree, build folders and trial data

**The owner**: `build/release-key.sh`, the tag, the last update by cable, and Google's registration (R9).

## Dependencies

```text
Phase 1 ─▶ Phase 2 ─┬▶ Phase 3 (app)  ──────┐
 (T003 ─▶ T021)     ├▶ Phase 4 (server, web) ├▶ Phase 6
                    └▶ Phase 5 (release) ───┘
```

- US2 has no part without US1's page, and US1 may not ship without US2's verdict: they are the MVP together.
- US3 needs only Phase 2. Until T027 the app never hears of a newer release; T013 tests it with made-up answers.
- T034 needs T012, T032 and T033. T042 needs the tablet connected.

## Side by Side

- Phase 2: T004 first, then T005 to T007, T011 and T012 together.
- Phase 3: T013 to T017 together; T018 to T021 are apart in files, except `api/`.
- The three lanes of Phases 3, 4 and 5.
