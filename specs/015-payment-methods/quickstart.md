# Quickstart: Checking Payment Methods

Shapes and texts: [attendant-api.md](contracts/attendant-api.md), [app-ui.md](contracts/app-ui.md),
[owner-web.md](contracts/owner-web.md). Data rules: [data-model.md](data-model.md).

## Prepare

- While building, use a check server with its own data and an emulator.
- Tables change in place. Before the owner's data is rebuilt: let the tablet send everything that waits, and
  back up `data/`. Then `laravel migrate:fresh`, setup, a price list with a ₱140.00 wash and dry, attendants
  Jun and Ana, the tablet enrolled again with app version 4.
- Saved codes of the owner's own accounts, and a second phone with another bank or e-wallet app. Real codes
  and receipts stay in `data/`, never in git.

## Automated checks

```bash
cargo test f015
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

On an emulator only, as it removes the app afterwards:

```bash
cd android && ANDROID_SERIAL=emulator-5554 ./gradlew connectedDebugAndroidTest
```

SC-002, SC-003, SC-004, SC-006, SC-007, SC-009, SC-010 and the number of SC-011 are part of these. The 30 seconds of
SC-011 are timed by hand in step 7.

## Measure first (research R14)

| # | Do | Record |
|---|----|--------|
| M1 | Give each real code to the reading module, as screenshot and as photo of a stand | read or not; bank, name, end of the account; the same for a second code of one account |
| M2 | Put ₱1.00 in each, show it on a screen, scan it from 30 cm with three other apps | for each pair: name right, ₱1.00 filled in, or refused |
| M3 | Photograph 30 receipts of 4 apps with the shop's tablet | right number filled in, offered, or missed; seconds |

## By hand

| # | Do | Expect | Covers |
|---|----|--------|--------|
| 1 | Open Payments in a new shop | Only Cash, nothing to change on it | FR-001, AS5-6 |
| 2 | Add a method from a saved code; time it | Right details, name filled in, `Add`; under 2 minutes | US1, SC-001 |
| 3 | Give a web link's code, a one-payment code and a photo without a code | Each refused with its own reason | AS1-4, AS1-5, AS1-7 |
| 4 | Sell on the tablet before trying the code | Plain code, `The customer types ₱140.00.` | AS3-1, AS2-4 |
| 5 | Try the code with the second phone, answer Yes, sell again | ₱140.00 is filled in on the second phone, with the right name; the code is there in under 1 second | US2, US3, SC-005, SC-006 |
| 6 | On the Counter tap `Code not accepted`; on the tablet tap Back | Counter: plain code. Tablet: the sale with all items, nothing recorded | AS2-5, AS2-7 |
| 7 | Add `Maya` with its number, timed; first leave the number empty, then type `12`; sell with it, by cash and with the bank method; void one; close the shift | Both refused at the number, the name stays; added in under 30 seconds; tablet and Counter show the number as typed and the amount, large; one total for each method, cash only in the drawer; each total opens its sales | US4, US6, SC-011 |
| 8 | Rename the method with the tablet on the sale screen; count seconds | The new name in 5 seconds or less; the old sale keeps the old one | AS5-1, AS7-3 |
| 9 | Cut the tablet off at the router; sell with the code; turn the method off on the web; sell again; reconnect | Both stored; the second says `Made with old details` | US7 |
| 10 | Take a photo of a receipt; compare; record | Number filled in; the owner sees the photo; the gallery does not | AS8-1, AS8-8, FR-034 |
| 11 | Correct one digit of a read number; photograph a receipt of another amount | The owner sees `Corrected, read …` and `Receipt says …`; the app warned before | AS8-4, AS8-5 |
| 12 | Refuse the camera, sell | Typing works | AS8-11 |
| 13 | Offline, sell with a photo, reconnect | The sale arrives first, the photo after it | AS8-7, FR-037 |
| 14 | Close the shift, sign in again, look for the photo | Not visible to the attendant; still visible to the owner | AS8-9 |
| 15 | Sell on the owner's Counter with the method | The same code and the same rules, no photo | AS2-9, FR-023 |
| 16 | Change the number of `Maya` with the tablet offline; sell on the tablet; reconnect | The tablet showed the old number; the sale is marked `Made with old details`; the next sale shows the new number | AS6-7, AS6-8 |
| 17 | Add `Test` with any number; `Delete`, `Cancel`; `Delete` again and confirm; add `Test` again | Nothing changes at first; then it is gone from the list, the Counter and within 5 seconds from the tablet; the new one is accepted | AS9-1, AS9-2, AS9-6 |
| 18 | Look at a method whose only sale was voided | `Turn off`, no `Delete` | AS9-3, AS9-4 |
| 19 | Open the list; sell with `Test` on the tablet; confirm `Delete` on the open page | Refused, `Test has been used …` | AS9-5 |
| 20 | Add `Late`; take the tablet offline; delete `Late` on the web; sell with it on the tablet; reconnect; read the change history | Stored, counted under `Late`, marked `Made with a deleted method`; the history says who deleted it and what it was | AS9-7, AS9-8 |

## Results (2027-01-02, for T105)

Release 0.4.1, without the owner, with made-up codes and numbers only. Steps marked "tablet" were done on the shop's own
tablet and server; the test sales there are voided. "Script" means a program that talks to the server as a tablet does.

| # | Result |
|---|--------|
| 1, 2, 3, 15, 17, 18 | Pass. The times of a person were not taken |
| 4 | Pass, tablet |
| 5 | Not done: needs a second phone with a payment app |
| 6 | Pass, tablet: after the try-out the code carries ₱140.00; Back returns to the sale with all items, nothing recorded. The button on the Counter: by the automated test only |
| 7 | Pass, tablet, with one fault found and repaired (69f30ec9): an empty number was refused with "Expected a value of type string". Shift: one total per method, only cash in the drawer, 610.00 expected |
| 8 | Pass, tablet: the new name after 4.7 s. A payment screen that was already open keeps the old name, as the contract says |
| 9, 16, 19, 20 | Pass by script |
| 10 to 14 | Not done: T136 |

T105 stays open: it asks for the owner, and step 5 is missing.
