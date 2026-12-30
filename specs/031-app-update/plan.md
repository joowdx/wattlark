# Implementation Plan: Update the app from the app

**Branch**: `031-app-update` when it is built; designs on `master` | **Date**: 2026-12-31 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/031-app-update/spec.md`

## Summary

The shop's server hands out the app that belongs to it. The app installs it after a tap, and only when the server says that
it supports it.

- **The image carries the app** with a short description (research R1), so an update needs no internet.
- **One version number**, from `Cargo.toml`, for both (R2).
- **A server supports apps up to its own version** and never a later one (R3). The app asks before the offer, before the
  download and right before installing (R5).
- **Two open addresses** (R4) let in an app that the server otherwise refuses, also before enrolment.
- **Android's own installer asks**, and ends with Open (R8).
- **A release is one thing** (R10): without a good, signed app nothing is published.

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new. Server: the framework's `File`, HTTP client, cache and ticks. Android: OkHttp, DataStore
and `FileProvider` of androidx.core, all there.

**Storage**: No table changes. The newest release in the cache; on the device one small DataStore and one file.

**Testing**: `cargo test`, vitest, Gradle unit tests, the update script on an emulator, the real tablet first and last.

**Target Platform**: Shop PC (Docker, linux/amd64); Android 8 (API 26) and up, target 37, ARM only for releases.

**Project Type**: Web application with a mobile client, and its release workflow.

**Performance Goals**: An update in under 3 minutes (SC-001). Two downloads at once do not slow selling beyond its limits.

**Constraints**: Works with no internet. The app talks only to the shop's server. Rust files at most 300 lines. Targets of
48 dp.

**Scale/Scope**: Two pages and a banner in the app, one page changed on the web, two addresses, one tick, one workflow. A file
of about 55 MB.

No open clarifications. The mock-up was accepted by the owner on 2026-12-31.

## Constitution Check

*Gate: before Phase 0, and again after Phase 1.* Version 5.0.1.

| Principle | Result |
|---|---|
| I. Laravel for Rust; the app is a client of the shop's server | Pass. The app gets the file and the answer from the shop's server only. What is supported is decided there |
| II. Append-only and tamper-evident | Pass. Nothing is recorded or changed. An update of the app is not an event of sales, shifts, prices, devices or users |
| III. Machines are the independent witness | Pass. Not touched |
| IV. Adapters and profiles | Pass. Not touched |
| V. Test-first | Pass. Tests are named after the scenarios and written first; every combination in one table |
| VI. Shop-local, offline-first, multi-shop | Pass. Works without internet. The daily look at the releases is extra, and its failure shows nowhere |
| VII. Laravel structure and SOLID | Pass. See below |
| Security constraints | Pass, with a reason given below for the two open addresses. The signing key is only a secret of the build service |

**Post-design re-check (after Phase 1)**: Pass. Points looked at again:

- The open addresses only read, and give out what is public in the image already.
- The server now calls the internet once a day. It reads one public list and sends nothing about the shop (R11).
- The file is checked against the key of the installed app, so even a server in wrong hands cannot install another app.
- An app from before this feature does not call the new addresses. It goes on as today until the last cable update.

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | The app on offer, the releases, and the versions are apart on the server; asking, judging, downloading, checking and handing over are apart in the app |
| Open/closed | A new place that opens the update calls one function; the verdict stays in one place |
| Liskov, interface segregation | No new trait on the server: each part has one real form, and tests use the framework's fakes |
| Dependency inversion | The verdict is a pure function. Handing over to Android is an interface in the app, because a test cannot answer Android's question |
| No needless layers | No going on from a half download, no list of supported pairs, no settings for the owner |

## Project Structure

### Documentation (this feature)

```text
specs/031-app-update/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/ (attendant-api.md, app-ui.md, owner-web.md, release.md)
├── mockups/app.html        # accepted
├── checklists/requirements.md
└── tasks.md                # by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── support/app_version.rs                         # new: name and code
├── services/app_package.rs, releases.rs           # new: the app on offer; the newest release
├── http/middleware/app_version.rs                 # api_version apart from supported_app
├── http/handlers/api/attendant/app_offers.rs, app_packages.rs   # new: show
├── http/handlers/phones.rs, http/resources/phones.rs
├── routes/api.rs, app.rs, config/wattlark.rs
resources/js/pages/Phones.tsx, types/index.ts
android/
├── app/build.gradle.kts, AndroidManifest.xml, res/xml/update_files.xml
├── whats-new/<version>.txt, signing-certificate.sha256          # new
├── scripts/update-check.sh
└── app/src/main/java/app/wattlark/attendant/
    ├── update/                                    # new: AppVersion, Verdict, UpdateStore, UpdateDownload,
    │                                              #      PackageCheck, AndroidInstaller, AppUpdate
    ├── ui/update/, ui/settings/                   # new: the two pages, the banner, the dot
    └── AppContainer, AttendantApp, api/, ui/offline/, ui/home/, ui/signin/, ui/lock/, ui/enrol/, ui/sale/, ui/queue/
build/app-package.sh, release-key.sh               # new
build/package.sh, Dockerfile, .github/workflows/image.yml, README.md
tests/f031_*.rs, tests/fixtures/app_versions.json
```

**Structure Decision**: The existing server, web and Android projects.

## Order of Work

1. **Proof on the tablet** (quickstart "First"): Open after installing, the setting, the key. It can change R8, so it comes
   before the app's part.
2. **Ground**: the version rule in Rust, Kotlin and Gradle; the two addresses; `build/app-package.sh`.
3. **Side by side**: the app (US1 and US2 together, since the verdict is one function); the website and the releases (US3);
   the workflow.
4. All checks once, twenty updates on the emulator, the real tablet.
5. **The owner**: the signing key as a secret, then the tag, then the last cable update of each device.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001, FR-001a, FR-001b | app-ui "Settings", "Banner and dot", "App update"; research R12 |
| FR-002 | research R4, R12; app-ui "The yellow bar"; attendant-api |
| FR-003, FR-004 | research R5, R8; app-ui "Banner and dot" |
| FR-005 | research R10; data-model "Description of the app" |
| FR-006, FR-007 | research R3, R5; data-model "Verdict" |
| FR-008 | research R1, R3; release |
| FR-009 | research R4, R6 |
| FR-010 | research R11 |
| FR-011, FR-013 | research R8, R12; data-model "Installing" |
| FR-012 | research R7 |
| FR-014, FR-015 | data-model "Installing"; quickstart "Twenty updates in a row" |
| FR-016 | research R6 |
| FR-017 | owner-web |
| FR-018 | research R2 |
| FR-019 | research R10; release |
| SC-001, SC-004, SC-005 | quickstart "On the shop's tablet", "The owner's checks" |
| SC-002 | data-model "Verdict"; quickstart "Tests" |
| SC-003 | quickstart "Twenty updates in a row" |

## Risks

| Risk | What is done |
|---|---|
| Google's developer check of 2027 refuses the app (R9) | The owner registers it; the cable goes on working |
| Android's installer has no Open on the tablet (R8) | Proven first; the other way is named |
| The signing key is lost | No device could be updated again. The copy in `data/` is in every backup |

## Complexity Tracking

No violation of the constitution. Additions that need a reason:

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| Two addresses without sign-in | A refused app and a device before enrolment must reach the update | Behind the token, the message "too old" would lead nowhere |
| The server is asked again after the download | It can be put back to an older version in between (AS2-3) | One question at the start could install an app that is no longer supported |
| A permission to install apps | Android asks for it from every app that installs | Without it only the cable is left |
