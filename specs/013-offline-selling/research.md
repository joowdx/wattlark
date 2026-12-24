# Research: Using the Attendant App Offline

Decisions for [spec.md](spec.md), made against the code as of `2a8a2f4`. Points that only a real tablet
can settle are collected in R16.

## R1. One path for every record

**Decision**: Every sale, void request, shift opening, shift closing and stock entry is written to a
list on the tablet first, then sent to one address, `POST /api/attendant/v1/records`. The five write
addresses of 010 (`shifts`, `shifts/current/closing`, `sales`, `void-requests`, `stock-entries`) are
removed. Their rules stay in the same actions.

A record is sent in one of two ways:

- **Attended**: the attendant is looking at the screen and nothing older is waiting. The server applies
  the 010 rules and may refuse (`price_changed`, `gcash_ref_used`, `shift_open` and the rest). A refusal
  stores nothing, the app takes the record back, its number is used again, and the screen says why, as
  today.
- **Waiting**: after 3 seconds without an answer, or when older records wait. From then on nobody can
  be asked, so the server never refuses: it stores the record or holds it for the owner.

**Rationale**: One path gives numbers without gaps, the same totals online and offline (SC-006), and
survives a crash between "Confirm" and the answer. Attended sending keeps every 010 scenario.

**Alternatives**: Keep the 010 addresses and queue only on failure: two paths to keep equal, and a
crash during sending loses the sale. Never refuse, even online: loses 010's price check in front of
the customer.

**Safety**: Only a definite refusal takes a record back. No answer, a server error or a crash turns it
into a waiting record. If the server had stored it after all, sending it again finds it by its key.

## R2. Exactly once

**Decision**: The tablet gives each record a random key. `phone_records` has one row per (tablet, key),
written in the same transaction as what the record changes. A key seen before gets the first answer
again. Records are processed in order, each in its own transaction, at most 50 per request.

**Rationale**: The key decides "same record" and the number decides order and gaps, so each has one job.
010 already does this for sales and stock with `submit_key`.

**Alternatives**: Number alone as identity: a number taken back in R1 would clash. One transaction for
the whole batch: one bad record would block the others (AS3-7).

## R3. Records that point to each other

**Decision**: A record names a shift or sale by server id or by the key of the record that made it. The
rows keep that key (`shifts.opened_key`, `shifts.closed_key`, `sales.submit_key`,
`void_requests.submit_key`).

**Rationale**: A sale can be made in a shift, and voided, before the server has seen either.

**Alternatives**: Ids made by the tablet: the framework's docs only promise ids that `create`
generates, and a tablet should not choose primary keys.

## R4. Held records

**Decision**: Each waiting record is tried inside a savepoint. If a rule refuses it, the savepoint is
rolled back and the record is kept as **held** with its content and one of these reasons:

| Reason | When |
|---|---|
| `made_after_revoke`, `made_after_disable` | made after the owner's change (AS6-4) |
| `unknown_sign_in` | the attendant never signed in on that tablet |
| `gcash_ref_used` | the reference is on another live sale |
| `unknown_price` | the item never had that price before the time made |
| `shift_already_closed` | a second closing of one shift |
| `void_live` | the sale already has a pending or approved void |
| `waits_for_held` | it belongs to a shift or sale that is itself held |
| `unreadable`, `cannot_store` | anything else |

The owner accepts or refuses with a reason. Accepting runs the same action again without the check that
the owner has just decided; if the database still cannot hold it, the page says why and it stays held.
Deciding a held shift offers the same decision for the records that wait for it.

A price that changed, or an item or machine that was retired, is not a reason to hold (AS3-4, AS3-5).
Nor is a password reset: the old password works on an offline tablet until its next contact (spec, Edge
Cases), so what was made with it is stored.

**Rationale**: Nothing is dropped, later records go on, and one rule covers every kind.

**Alternatives**: Store everything with a warning: records made after a revocation would count without
the owner's agreement.

**Limit**: When the server cannot record at all (database busy, history check failed), nothing is
stored or held. The app keeps its records and tries again.

## R5. Who may send, and as whom

**Decision**: `POST /records` and `POST /contact` use the tablet's own token, with no session. A revoked
tablet's token is still recognised here, only to deliver old records and learn that it is revoked.
Attended sending also needs the attendant's session.

Each password sign-in online creates a **sign-in** row for that attendant and tablet, and gives the
tablet its id and a random key. Every record names its sign-in. The server checks that it belongs to
that tablet and attendant and is not newer than the record.

**Rationale**: Records must leave with nobody signed in (AS3-6). The sign-in ties a record to a person
who proved their password on that tablet.

**Alternatives**: Keep session tokens for sending: they end at sign-out and at closing, before the
records have left.

## R6. Signing in offline

**Decision**: The sign-in key from R5 is stored encrypted twice: with a key derived from the password
(PBKDF2-HMAC-SHA512, 210,000 rounds, own salt), then with the Android Keystore. The right password is
the one that opens it. At the next contact the app exchanges the key for a session
(`POST /sessions/resumed`). A password reset, a disable or a revoke ends the sign-in, so the exchange is
refused and the app signs out (AS7-8). After 5 wrong passwords the app waits 1 minute, then 2, 4, up to
15. A restart begins the wait again.

**Rationale**: No password or password hash is stored, and the server can tell that the right password
was typed offline. PBKDF2 with SHA-512 is in Android from API 26, the app's lowest
([SecretKeyFactory](https://developer.android.com/reference/javax/crypto/SecretKeyFactory)), so no
library is needed.

**Alternatives**: Keep the password until the server is back: worse to lose. Trust the tablet's word:
anyone with the tablet's token could act as any attendant.

## R7. The PIN lock

**Decision**: The lock is only in the app; the server knows nothing of PINs. The PIN goes through the
same derivation with 20,000 rounds, then through an HMAC key that cannot leave the Android Keystore. Only
the result, the salt and the count of wrong attempts are stored, and the count is saved before the answer
is shown.

- The app locks 15 minutes after the last use, measured on a clock that settings cannot change. Use is a
  touch, a key or what a screen reader or switch presses, in the app or in a sheet over it, and opening
  the app. It also locks whenever it is opened anew: Android 8 to 11 keep the process of a closed app.
- A PIN opens only its own attendant's session. When the Keystore fails there is no PIN to check, and the
  password opens the app.
- The lock replaces the screen instead of covering it, so a screen reader cannot reach what is behind.
  Typed data stays in the view models.
- The session and its token are kept encrypted across restarts. The server no longer ends idle sessions.
- "Someone else" ends the session here at once and on the server at the next contact.

**Rationale**: 4 digits are only 10,000 choices. The Keystore key ties guessing to the tablet, and the
5-attempt limit ends it there. More rounds would add little to that and make opening slow: with 210,000 the
longest of 10 unlocks took 612 ms on an emulator on 2026-12-24, over the half second of R16.

**Alternatives**: Check the PIN on the server: does not work offline, and FR-027 keeps it off the
server. Android's own screen lock: one lock for the tablet, not one per attendant.

## R8. Keeping records on the tablet

**Decision**: SQLite through Android's own `SQLiteOpenHelper` in the app's private storage, one database
`shop.db`. Write-ahead logging is off and `synchronous` is `FULL`, so a record is on the disk before the
screen says it is saved. Content is encrypted with the Keystore cipher that exists. Settings stay in
DataStore. View models see an interface with a memory version for unit tests.

**Rationale**: Three small tables. `FULL` waits for the disk at each commit, while the faster mode can
lose the last ones when power is cut
([Android's advice](https://developer.android.com/topic/performance/sqlite-performance-best-practices)).

**Alternatives**: Room 2.8.5 or 3.0.3: a code generator and plugin for three tables, and support for
Kotlin 2.5.0 is not stated in its notes. DataStore: rewrites the whole file for each sale.

**Limit**: A full disk makes the write fail. The app then says "Not saved. This tablet is full." and
keeps the sale on the screen.

## R9. Sending with the app closed

**Decision**: While the app is open it sends by itself. For the rest, WorkManager 2.12.0 runs one job
every 15 minutes: make contact, send what waits, stop. The job has **no network condition**.

**Rationale**: WorkManager's `CONNECTED` condition is reported to need a network with working internet
on API 26 and up
([gist](https://gist.github.com/tfcporciuncula/99618ec92810c9ae8f5e4fa0b57d078c); Android's own notes do
not say). The shop's Wi-Fi may have none, so the job would never run. A job that finds no server ends
in seconds. Charging lifts most limits on background work
([Android](https://developer.android.com/topic/performance/power/power-details)), and a counter tablet
usually stands on its charger.

**Alternatives**: A service that always runs: a permanent notification and battery use for a rare case.

**Limit**: On battery with the screen off for long, Android may delay the job past 20 minutes. SC-004's
closed-app figure is measured on the charger; quickstart also records the figure on battery.

## R10. The time a record was made

**Decision**: Every answer carries the server's time. The app keeps, for each start of the tablet
(`BOOT_COUNT`), the last server time and the tablet's running clock (`elapsedRealtime`) at that moment.
A record stores the start and the running clock. Its time is worked out **when it is sent**, from the
pair of its own start.

- If the tablet restarted while offline and reached the server before the next restart, its records are
  exact after all.
- Only records from a start that never reached the server are uncertain. They get the last known time
  plus the time since that start, are never earlier than the record before, and are marked.
- The server moves a time that is later than arrival, or earlier than the previous record of that
  tablet, to that limit and marks it uncertain.
- An attended record uses the server's clock for both times.

**Rationale**: `elapsedRealtime` and the start count do not follow the date setting (AS5-4).

**Alternatives**: The tablet's date and time: anyone can set it. Marking every record after a restart:
the owner would see warnings for times that are in fact exact.

## R11. Stored times and what reads them

**Decision**: `ts_ms`, `opened_ms` and `closed_ms` now mean **when it was made**. New columns hold the
arrival and whether the time is certain. For anything recorded online or on the web, both times are the
server's clock and equal.

**Rationale**: Item totals, days, prices, the machine check and stock reports already read `ts_ms`, so
they place late records correctly with no change. "Late" on screens means arrival more than 1 minute
after making.

**Alternatives**: Keep `ts_ms` as arrival and add a made time: every reader would have to change.

## R12. Shift figures when things arrive late

**Decision**: The closing figures stay as stored. At closing, the server counts the cash of sales made
up to the closing time. After it, the shift shows an adjustment: the same sum worked out now, minus the
stored one, with its causes (late sales, voids approved later).

Where a sale counts:

- An attendant's sale stays in its shift. If it was made after the closing time it is shown as "made
  after closing" and is in no closing figure.
- An owner's sale counts in the shift that was open when it was made. That is normally the one the
  server stored. It differs only when an opening or closing arrives late: AS6-5, and an owner's sale
  recorded with no shift while the tablet had already opened one offline.
- The machine check places sales made after closing by time, like sales with no shift (011).

**Rationale**: FR-019 asks for the result as if everything had arrived in time, and FR-018 forbids
changing stored rows, so the place is worked out when read.

**Alternatives**: Move the sale to another shift: changes a stored sale.

## R13. Two shifts at once

**Decision**: A waiting shift opening is stored even if another shift is open. It then names that shift
in `overlaps_id`, and the one-open-shift index covers only shifts without it. Attended openings are
refused as today. "Overlapped" on screens is worked out from the times, so it also covers shifts that
are already closed. The machine check treats shifts that overlap as one group and shows the same
verdict on each, naming the other.

**Rationale**: One machine cycle cannot be given to one of two people at the counter, and pairing sales
with cycles is ruled out (004).

**Alternatives**: Drop the index: 003 would lose its protection for the normal case.

## R14. Units on hand and count variances

**Decision**: On hand is the last count that was not reversed plus the entries made after it. A
variance is the counted units minus what the entries made before the count give. Both are worked out
when read, in the order made. The stored `expected` and `delta` of a count stay as they were at arrival.
The app shows the last received units with the effect of its waiting records.

**Rationale**: A sum of all changes would subtract a late sale that the count had already covered
(spec, edge cases). With nothing late, both ways give the same number, which a test checks.

**Alternatives**: Write a correcting entry when a late sale arrives: a stock movement that nobody made.

## R15. Knowing that the server is there

**Decision**: While the app is on screen it makes contact every 3 seconds with a 2-second limit, and at
once when Android reports a network change. After a failure it tries every second. The bar shows when 5
seconds pass from the start of the first failed try without a success, and turns to "Back online" at
the first success.

Contact also carries: how many records wait, whether the app is on screen or in the background, the
server's time, the last number that the server has, and whether the tablet, the sign-in and the session
are still valid.

The server keeps when the next contact is due: 1 minute with the app on screen, 35 minutes in the
background. A tablet that is overdue is offline. Owner screens say so only when that tablet could still
have something for the shown period: it has waiting records, a signed-in attendant or an open shift.

**Rationale**: Loss shows within 3 + 5 seconds (SC-003) and a drop under 5 seconds shows nothing
(AS2-5). One small request every 3 seconds is light for the shop PC.

**Alternatives**: Trust Android's network state: it cannot tell that the server is stopped. A constant
open connection: Android ends it in the background, and one more thing to fail.

## R16. To be measured on the tablet first

These cannot be settled by reading. The first Android tasks measure them, before screens are built.

| Question | If the answer is no |
|---|---|
| Does the 15-minute job run and reach the server with Wi-Fi that has no internet, the app closed and the tablet on its charger? | Add Android's Wi-Fi callback that starts the app, then state the measured time |
| May a background job use the local network with the Android 17 permission granted? | Send only while the app is open, and change SC-004 with the owner |
| Is unlocking under half a second with 210,000 rounds? | Lower the rounds for the PIN only. Done (R7); M3 still measures it on the tablet |

## R17. Order of work and tests

**Decision**: 011 US2 (T027 to T037) comes first, because placing sales by time (R12) builds on it.
Then: times and tables, server intake, tablet list and sending, the bar, a whole day offline, the
owner's screens, the PIN lock. Each step leaves a working system.

Tests are written first, named after their scenario (`f013_as3_2_…`, `f013 AS6-4`), and seen failing.
Beyond the scenarios:

- **SC-005**: 50 seeded runs in which the connection is cut before, during or after the server stores a
  record, against a server that follows [device-records.md](contracts/device-records.md).
- **SC-006**: generated days, each recorded once online and once offline then sent, compared figure by
  figure on the real server code.
- **010**: its scenarios keep their names and go through `/records` by the shared test helper. The idle
  sign-out scenario is replaced by AS7-2.
