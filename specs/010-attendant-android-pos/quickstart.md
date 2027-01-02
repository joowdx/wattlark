# Quickstart: Attendant Android POS with Stock Tracking

Validation guide. Shapes are in [contracts/attendant-api.md](contracts/attendant-api.md) and
[data-model.md](data-model.md); this file only says how to prove the feature works.

## Prerequisites

- Server builds and migrates: `cargo build`, `laravel migrate:fresh` (migrations are edited in
  place; there is no old data).
- An owner account, one shop with a washer and a dryer on plugs, and one attendant (005/003 screens).
- Android Studio with SDK 37 and its bundled JDK; a phone or emulator on the same LAN as the server.
- Frontend assets built for browser tests: `npm run build`.

## Automated checks

```bash
cargo test f010
```

```bash
cargo clippy --all-targets
```

```bash
npm run types && npm run lint
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

```bash
cd android && ./gradlew connectedDebugAndroidTest
```

Each AC ID in spec.md must appear in at least one test name (server `f010_*`, app tests for AS1-5,
AS1-6, AS1-9, AS7-2, and story 8 except AS8-10 and AS8-11, which are the server's). `grep -rn "as1_5\|AS1_5" tests android/app/src` style checks are part of
`/speckit-analyze`.

## Manual end-to-end (shop LAN, internet off)

1. **TLS front**: start the server (`laravel serve` or the Docker image with port 8721 published).
   `openssl s_client -connect <server-ip>:8721` shows a self-signed P-256 certificate; its SPKI
   SHA-256 matches the fingerprint on the owner's `/phones` screen.
2. **Kinds**: on `/catalogue` add Wash (washing), Dry (drying), Detergent (product,
   unit "sachet", opening 24, low-stock 5) and Shoe cleaning (service). `/stock` shows Detergent 24.
3. **Enrol**: on `/phones` create an enrolment for "Counter phone"; scan the QR with the app. The
   device appears as enrolled. A second scan of the same code is refused (`code_used`); a code
   older than 10 minutes is refused (`code_expired`).
4. **Owner refused**: sign in on the app with the owner login → "use the browser". Sign in with the
   attendant → shift screen. Sign in on the browser as the attendant → "Use the Wattlark app".
5. **Sell**: open a shift with 500.00; record Wash (Washer 2), Dry (Dryer 1), Detergent ×2, Shoe
   cleaning ×1, cash. The owner's `Shifts/Show` lists the sale with the device name; `/stock` shows
   Detergent 22 with a `sold` entry naming the sale. Toggle airplane mode before tapping record:
   the app says the server cannot be reached and the sale stays on screen; reconnect and record —
   exactly one sale exists.
6. **Void**: request a void of that sale from the app; Detergent stays 22. Approve it in the
   browser; Detergent shows 24 with a `voided_back` entry.
7. **Stock in / write-off / count**: in the app, stock in 48 (note "DR 1234") → 72; write off 1
   "damaged" → 71; count 69 → variance −2, on hand 69. `/stock` for today shows missing 2 and its
   value at the current price. Reverse the stock-in in the browser with a note → on hand 21.
8. **Revoke**: revoke "Counter phone" on `/phones`; the app's next action returns to the
   enrolment screen.
9. **Close**: re-enrol, sign in, close the shift with a counted amount; the summary matches 003's
   rules and the app returns to sign-in.
10. **Tamper**: edit a `stock_entries` row directly in SQLite; the trigger refuses it. Drop the
    trigger and edit again; `/system` history verification reports the mismatch and app writes get
    503 `audit_broken`.
11. **Look and reach**: in a bright room, check that every screen can be read; the sale bar shows the
    running total and Pay; at 200 % system font size with TalkBack on, every tile reads its name,
    kind, price and stock, and a wash + dry + two-product sale takes at most 8 taps and under
    25 s (SC-001; [contracts/app-ui.md](contracts/app-ui.md)).
12. **Dark and highlight** (AS8-1 to AS8-4): on a phone whose own theme is light, open the app: no white
    flash, every screen dark, highlight green. Tap the avatar on Sell, choose Amber: buttons, selected
    chip and badges turn amber at once, "Low" stays as it was. Close the app from the recent apps list
    and open it: still amber, also on sign-in. Revoke and enrol the phone again: still amber.
13. **Running machines** (AS8-5 to AS8-9, SC-010): with a load running in one washer, open Sell and tap
    Wash. Only that washer's picture moves and its row says "Running"; the others say "No cycle seen".
    When the owner's status page leaves Running, the picture stops within 6 s. Stop the server: every row
    says "State not known" and a machine can still be chosen.
14. **Reduced motion** (AS8-7): ask the phone's owner to turn on "Remove animations", or use a phone that
    has it on. Nothing moves and the words are still there.
15. **Smooth and accepted** (SC-011, SC-012): with 10 machines running in a test shop, scroll Sell and the
    machine choice. Then the owner goes through every screen beside
    [`app-look.html`](mockups/app-look.html), in both highlights, and accepts it or says what to change.

## Done when

All automated checks pass, every manual step behaves as written, and the Docker image exposes 8721
with `android/` excluded by `.dockerignore`.

### Manual run, 2026-12-24 (T078, not done)

Debug build 0.1.0 on a Samsung SM-X133 tablet over the shop LAN, server on the Mac. The internet
was **not** switched off.

| Step | Result |
|---|---|
| 1 TLS front | Pass |
| 2 Kinds | Pass |
| 3 Enrol | Pass by typed code, and used and expired codes are refused (expired checked by HTTP). QR scan not run: camera permission not granted |
| 4 Owner refused | Pass. An open shift from an earlier day skips the shift screen and lands on Sell |
| 5 Sell | Pass. Tested by stopping the server instead of airplane mode; one sale stored after the retry |
| 6 Void | Pass |
| 7 Stock | Pass after a fix: the owner's stock page left out the notes of stock-ins and counts (AS6-2) |
| 8 Revoke | Pass |
| 9 Close | Pass: expected 500.00, counted 490.00, difference −10.00 |
| 10 Tamper | Pass after a fix, on a copy of the database. The trigger refuses the edit and `/system` reports the history broken. App writes first went through; their routes now sit under `audit_ok`, they get 503 `audit_broken`, and the tablet shows "Recording has stopped. Call the owner." |

### Steps 11 to 15 in part, 2027-01-02

Release 0.4.1 on an emulator with Android 14 and a practice shop with pretend meters.

| Step | Result |
|---|---|
| 12 Dark and highlight | Pass for Amber: kept after the app is stopped and opened, and on the enrolment screen after a revoke. The first picture of the app is dark. Not tried with a light phone theme |
| 13 Running machines | In part: only the running machine's picture moves and its row says "Running". The 6 s limit is not settled: the picture stopped 8.2 s after the power fell, but the limit counts from the server's own change of state, and that moment was not recorded. With the server stopped the choice says "Machine states are not available while offline." once instead of "State not known" in every row; a machine can still be chosen |
| 11, 14, 15 | Not done: a bright room, a changed phone setting, and the owner |
