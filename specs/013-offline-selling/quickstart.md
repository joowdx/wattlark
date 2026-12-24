# Quickstart: Checking Offline Work

Shapes and texts: [device-records.md](contracts/device-records.md), [app-ui.md](contracts/app-ui.md),
[owner-web.md](contracts/owner-web.md). Data rules: [data-model.md](data-model.md).

## Prepare

While building, use the `wattlark-check` server and an emulator; the owner's data and tablet come in only
at T097.

Tables change in place, so back up `data/`, run `laravel migrate:fresh` and go through setup: one shop,
two washers, two dryers, a price list with a product at 10 on hand, attendants Jun and Ana, one enrolled
tablet. Sign in as Jun on the tablet once and choose a PIN.

"Stop the server" means the program on the shop PC. "Cut the Wi-Fi" means at the router. Leave the
tablet's own settings alone except in step 9.

## Automated checks

```bash
cargo test f013
```

```bash
cargo test
```

```bash
cargo clippy --all-targets
```

```bash
npm run types && npm run lint && npm run format:check && npm test && npm run build
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

On an emulator only: this removes the app afterwards, with its enrolment and its waiting records.

```bash
cd android && ANDROID_SERIAL=emulator-5554 ./gradlew connectedDebugAndroidTest
```

SC-005 (50 cut connections) and SC-006 (same day online and offline) are part of these.

## Measure first (research R16)

| # | Do | Record |
|---|----|--------|
| M1 | Router with no internet, tablet on its charger, one waiting record, close the app, then start the server | minutes until it arrives; three times |
| M2 | The same on battery, screen off for an hour before | minutes until it arrives |
| M3 | Unlock with the PIN 10 times | the longest time |

## By hand

| # | Do | Expect | Covers |
|---|----|--------|--------|
| 1 | Jun opens a shift; stop the server; count seconds | The bar shows within 10 seconds | AS2-1, SC-003 |
| 2 | Sell a wash and 2 of the product for cash | "Saved on this tablet" in 3 seconds or less; 8 on hand, `this tablet`; bar says 1 waiting | AS1-1 to AS1-6, SC-002 |
| 3 | Tap the bar | Since when, and the sale; nothing to change or delete | AS2-4, AS5-2 |
| 4 | Cut the Wi-Fi, start the server, change the product's price on the web, sell it at the old price on the tablet, restore the Wi-Fi | Stored at the old price; the bar goes away by itself | AS3-1, AS3-4 |
| 5 | Stop the server; sign out; sign in as Jun; sell 3, request a void, record stock in, a write-off and a count; close the shift | All accepted; expected and difference "can still change"; signed out | US4, SC-001 |
| 6 | Signed out as in step 5, close the app, restart the tablet, start the server, leave the tablet on its charger | Everything on the web within 20 minutes, once each, with the times made | AS3-6, AS5-1, SC-004 |
| 7 | Leave a half-made sale for 15 minutes; come back and type the PIN | Locked with only the name; then the same sale, in under 5 seconds | AS7-2, AS7-3, SC-009 |
| 8 | Type a wrong PIN 3 times, close the app, open it, 2 more times | Only the password opens it, then a new PIN | AS7-4, AS7-5 |
| 9 | Offline, the shop's user moves the tablet's clock 3 hours ahead, sells, and sets it back | The sale has the right time on the web | AS5-4 |
| 10 | Offline, restart the tablet, sell, restart it again, then restore the Wi-Fi | In order, "Time not certain" | AS5-5 |
| 11 | Cut the Wi-Fi; close Jun's shift on the web; sell 1 on the tablet; restore | In Jun's shift under "Made after closing" | edge case |
| 12 | Cut the Wi-Fi; revoke the tablet on the web; sell 1; restore | The tablet says it was revoked; the sale is under Held records and in no total; accept it with a reason and it counts | AS6-4, AS7-8 |
| 13 | Compare the shift page, stock and the check with the notes from steps 1 to 6 | Offline stretch, late sales and adjustment shown; figures match by hand | US6, SC-006 |
| 14 | Show an attendant the app offline for the first time and ask what it means | Offline, saved, nothing to do | SC-008 |
