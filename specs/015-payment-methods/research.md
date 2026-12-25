# Research: Philippine Payment QR Codes

Read on 2026-12-24 for spec 015. The official technical specification is kept by the Philippine Payments
Management, Inc. and was not found in public. The layout below comes from real codes decoded by others, so it
is **observed, not official**. The technical decisions (R1 to R17) follow the findings.

## What a code holds

The content is text: numbered fields, each with a length, following the EMVCo merchant-presented format.

| Field | Meaning | Example |
|-------|---------|---------|
| 01 | `11` reusable, `12` for one payment | `11` |
| 27 | Personal account (`com.p2pqrpay`), now called InstaPay QR | |
| 28 | Business account (`ph.ppmi.p2m`), now called QR Ph | |
| 27/28, part 01 | Identification code of the bank or e-wallet | `GXCHPHM2XXX` GCash, `PAPHPHM1XXX` Maya, `BOPIPHMMXXX` BPI, `BNORPHMMXXX` BDO |
| 27/28, parts 03 and 04 | Account as the bank knows it. The use of each part differs by bank. For GCash it is not the mobile number | |
| 53, 58 | Currency `608` (peso), country `PH` | |
| 54 | Amount, optional | `140.00` |
| 59, 60 | Account name, city. Personal GCash codes hide part of the name | `JU******N D.` |
| 62, 80, 88 | Extra data of the bank, mostly on business codes | |
| 63 | Check digits (CRC-16) over everything before them | `A1B2` |

No field says "bank" or "e-wallet", and the bank's name is not in the code.

Sources: [decoded real codes and field notes](https://github.com/viraatdas/meridian/blob/HEAD/docs/research/api-notes/qr-schemes.md),
[@qrph/qrph](https://github.com/qrph/qrph), [emvqr-parser](https://github.com/AbrahamOsmondE/emvqr-parser).

## Putting the amount in

Set field 01 to `12`, write field 54, and compute field 63 again.

- One developer reports doing this with their own money on 2026-07-31: ₱1.43 was filled in and arrived as
  ₱1.43, with GCash and MariBank, on personal codes.
- The same report says that GCash refuses an amount while field 01 is still `11`, and refuses the code when a
  reference was added in field 62.
- It compares every account field of the new code with the original before showing it.

Source: [setnayan-platform pull request 5747](https://github.com/iscasasola/setnayan-platform/pull/5747). This
is one unofficial report. **Nothing was found for Maya, for BPI, or for changed business codes.** Business
codes are the bigger unknown: they carry the bank's own data in field 62, and some banks may accept an amount
only in codes they made. This is why the spec asks for a try-out (US3) and a fallback (AS2-4, AS2-5).

To do before building US1: try real codes of the owner's own accounts, each scanned from at least two other
apps.

## Reading a receipt photo

- Google's [ML Kit text recognition](https://developers.google.com/ml-kit/vision/text-recognition/v2/android)
  has a version built into the app: it works without a connection from the first start, adds about 4 MB for
  each processor type, and needs Android 5 or later. The app needs Android 8 already and may already ask for
  the camera.
- GCash receipts mark the number with ["Ref No."](https://techpilipinas.com/gcash-reference-number/). No
  public description of the receipts of other apps was found, so the words to look for, and whether the server
  can use the 6 to 32 letters and digits rule for all of them, must be checked with real receipts.
- Photos of a phone's screen can have glare and patterns. How often reading works is not known until it is
  tried (SC-008).

To do before building US8: collect receipts of the apps customers use, with names and numbers covered.

## Rules

- [BSP Circular 1055 (2019)](https://www.bsp.gov.ph/Regulations/Issuances/2019/c1055.pdf) makes banks and
  e-money issuers use one national QR standard. It binds them, not shops. The document with "the prescribed
  structure and design" is kept by the payments body.
- [BSP Memorandum M-2026-017 (8 May 2026)](https://www.bsp.gov.ph/Regulations/Issuances/2026/M-2026-017.pdf)
  tells banks to keep "clear and effective differentiation between merchant accounts and personal accounts"
  and to prevent misuse of QR codes by others than the registered merchant. It sets no rule for shops.
- [PayMongo](https://www.paymongo.com/blog/bsp-updates-2026), a payment company, says a business should use a
  QR Ph business code, and that its fees are paid by the merchant.
- No public rule was found on drawing a code again, or on using the QR Ph and InstaPay marks.

# Technical Decisions

## R1. Reading the picture on the server

**Decision**: The page uploads the picture. The server finds the QR code with `rqrr` 0.11 and `image` 0.25
(PNG, JPEG and WebP only, at most 8 MB and 40 megapixels). It tries the picture as it is, then with light and
dark swapped. No code and two codes are refused. The picture is never stored.

**Rationale**: The checks are rules, so they belong on the server (constitution I), and nothing leaves the
shop. Both crates are pure Rust. Tried on 2026-12-24 with made-up codes: a 1080 x 2400 screenshot, half size
as JPEG, turned by 90 degrees, blurred, and with 24 % of the width covered in the middle were all read in
under 0.12 seconds; two codes in one picture were both found. A code drawn light on dark was only read once
swapped, hence the second try.

**Alternatives considered**: Reading in the browser: needs a JavaScript library, and the server must check
the text anyway. `rxing`: many code types that are not needed. A live camera on the web page: the spec makes
it optional; the file field already opens the camera on a phone.

## R2. One module that knows the format

**Decision**: `src/support/payment_qr/`, without database or framework: `fields` splits and joins the numbered
fields and computes the check digits, `code` applies FR-009 and puts an amount in, `banks` maps
identification codes to suggested names, `picture` is R1. Checks run in this order, and the first that fails
is the refusal:

1. `bad_picture` (not one of the three kinds, or too large), `unreadable`, `two_codes` (picture)
2. `not_payment_code`: the text does not start with `000201`
3. `damaged`: check digits differ, or the fields do not add up
4. `not_philippine`: field 58 is not `PH` or field 53 is not `608`
5. `unknown_kind`: not exactly one of fields 27 (`com.p2pqrpay`) and 28 (`ph.ppmi.p2m`)
6. `no_account`: no bank code, or neither part 03 nor part 04
7. `one_payment`: field 01 is not `11`, or field 54 exists

Lengths count characters, and the text must be UTF-8. Fields that are not named here stay as they are.
**The account** is the bank code with parts 03 and 04 together. Its end is the last four characters of part
04, or of part 03 when there is no part 04.

**Rationale**: One place per reason to change. The table of banks is a suggestion for a text field and is used
by no rule (FR-003, FR-011).

**Alternatives considered**: An EMV library: none for Rust is maintained, and the needed part is about 150
lines. Bank names in the database: nobody would maintain them, and the owner can type any name.

## R3. A method is an identity with versions

**Decision**: `payment_methods` holds only which shop a method belongs to. Everything that can change is in
append-only `payment_method_versions`: name, on or off, asks for a reference, code, full name, try-out answer,
from when and by whom. Any change ends the current version and adds one. A sale names the **version** it was
made with.

**Rationale**: `item_prices` already works like this. AS5-1, FR-024, FR-020 (a new code starts without an
answer), FR-028 (R6) and "the page keeps the answer" need no rule of their own.

**Alternatives considered**: Columns changed in place, with name and account copied into each sale: the same
facts in three places, and no way to tell what a tablet knew. A table of its own for try-outs: only its last
answer is ever used, and older versions keep the others.

## R4. Cash is not a row

**Decision**: `sales.payment` is `cash` or `method`; `payment_version_id` is set exactly for `method`. Cash is
shown first in every list by the server, and the name "Cash" is taken.

**Rationale**: What is no row cannot be renamed, turned off or missing (FR-001, AS5-6), a new shop needs no
preparation, and the drawer rules keep asking `payment == cash`.

**Alternatives considered**: A cash row for each shop: needs creating with every shop, four rules to protect
it, and a lookup before each cash figure.

## R5. Reference numbers

**Decision**: `gcash_ref` becomes `payment_ref`, with 003's form (6 to 32 letters and digits, no spaces). It is
required when the version used asks for one. A number on a live sale of the shop is refused whatever the
method. The code `gcash_ref_used` becomes `reference_used`, also as a reason for holding a record.

**Rationale**: FR-005. The sale's own version decides, so an offline sale is judged by what the tablet knew.

**Alternatives considered**: One number per method: the same receipt could pay two sales.

## R6. Sales with old details

**Decision**: The server accepts any version that the method ever had, online too, and never refuses a sale because
a method changed. The owner sees "Made with old details" when the version's name, code, number or on/off was no
longer the current one at the time the sale was made. This is worked out when read. A sale of a deleted method has
its own mark (R16).

**Rationale**: The customer has already paid by then, so refusing would lose a real payment (FR-028). The same
holds in the few seconds before a tablet hears of a change. The app offers only methods that are on (FR-006).

**Alternatives considered**: Holding such sales for a decision as in 013: the spec says stored. Refusing them
online only: two rules for one case, and the customer has paid there too.

## R7. Tablets learn of a change in 5 seconds

**Decision**: The answer to `POST /contact`, asked every 3 seconds, gains `methods_revision`: how many versions the
shop has, plus how many of them have ended, counted on from the time the server started. When it differs from the
kept list's, the app fetches `GET /payment-methods` at once. The list is a new `Answer` in `ShopCache`.

**Rationale**: Versions are only added and end only once, so the number rises with every change, and also when a
method is deleted (R16), which ends a version and adds none. A rebuild of the shop's data (017) carries over the
current versions only; counted from the server's start, the number is one that no tablet has met. No new polling: 3
seconds plus one small request (AS7-3).

**Alternatives considered**: Methods inside `/catalogue`: it is fetched when a screen opens, not on change. A
push connection for the app: a new mechanism for a rare event.

## R8. Putting the amount in, on the server and on the tablet

**Decision**: Both do it the same way: split the text into fields, set 01 to `12`, put 54 in its place
(between 53 and 58), join, compute 63. Then every field except 01, 54 and 63 is compared with the owner's
code, and any difference means that nothing is shown (FR-018). The amount is written `140.00`, always with two
decimals. The server's module draws the owner's Counter and the try-out; `pay/PaymentQr.kt` draws on the
tablet. Both are tested against one file, `tests/fixtures/payment_qr.json`.

**Rationale**: A tablet must do it offline (FR-027), and doing it the same way online makes AS7-1 true by
itself. It is a text format, not a business rule: whether a code takes an amount is decided by the server and
sent as `takes_amount`.

**Alternatives considered**: The server sends codes for all amounts: impossible. A text with a gap for the
amount: the tablet must split the fields for the comparison anyway.

## R9. Drawing the code

**Decision** (the owner, 2026-12-24: no plain codes): every payment code has the look of the owner's Paayo
app, in Wattlark's colours. Dark modules (`#04210f`) that run into each other with round ends, eyes with a
green ring (`#16a34a`) and a dark centre, and the bolt on a light green disc (`#4ade80`) in the middle, a
twentieth of the code's area. Error correction H (30 %) makes up for the modules under it. The white edge is a
tenth of the picture on each side, more than the 4 modules a scanner needs.

Web: the server's `support/payment_qr/drawing.rs` as SVG in an `<img>`. App: ZXing `core` 3.6.0 for the
pattern, `pay/QrPattern.kt`, drawn on a Compose canvas. The picture with its edge is at least 320 dp wide on a
phone (the code itself 4 cm) and 440 dp on a tablet, smaller only if the screen is. On the web it is 352 CSS
pixels wide, and never under 280. The code that enrols a phone is not a payment code and stays plain.

**Rationale**: A scanner needs about a tenth of the distance as width: 3 cm for 30 cm (FR-016). The owner
scanned this look with GCash and Maya: the payment screen had the amount. The plain drawing of the same text
failed in GCash. ZXing is plain Java, so unit tests can read back what was drawn (SC-003). Readers in
libraries (`rqrr`, ZXing) look for sharp corners of the eyes and may not find this look, so the tests read the
modules where they stand; the search is proven with real apps (quickstart M2).

**Alternatives considered**: ML Kit, already in the app, only reads. An own encoder: hard to get right.

## R10. Totals by method

**Decision**: A service `method_totals` adds up any set of sales by method; `shift_totals`, periods and days
without a shift use it. Closing a shift stores its totals in `shift_method_totals` in place of
`shifts.gcash_minor`. A total has the name that its newest sale was made with.

**Rationale**: One place adds up money (SC-007). Totals follow the method, as the spec says, so a method whose
account was replaced during a shift has one total; its list of sales shows the account of each.

**Alternatives considered**: JSON in the `shifts` row: cannot be checked by the database.

## R11. The receipt photo on the tablet

**Decision**: CameraX (`ImageCapture`, in memory) takes it; ML Kit text recognition 16.0.1, the version inside
the app, reads it at full size. Then it is made smaller (long side 1600 px, at most 300 KB, a new JPEG without
place or device data), hashed, and written sealed with the key of `shop.db` before the sale is recorded. If
writing fails, the sale has no photo. Nothing goes to the gallery.

`pay/ReceiptReader.kt` gets lines with their positions and gives numbers and an amount. Numbers count when
they fit the reference form and stand beside or below general words (`ref`, `reference`, `trace`,
`transaction`, `confirmation`). One is filled in; several are offered with their words. Bank names are not
looked for (FR-003).

ML Kit reads on the device and does not send picture or text, but it reports
[figures about its own use](https://developers.google.com/ml-kit/terms) to Google. The QR scanner already in
the app does so too. The app must talk only to the shop's server (constitution I), so the part that sends them
(`com.google.android.datatransport`) is taken out in the app's manifest. A test on the emulator checks that it
is gone and that both readers still work.

**Rationale**: FR-030, FR-034. The reader works on text only, so it is tested without a camera.

**Alternatives considered**: Tesseract: larger and weaker on photos. Reading on the server: not possible
offline.

## R12. The photo travels after the sale

**Decision**: The sale's record carries the photo's SHA-256, how the number was obtained, what was read, and
the amount read. These are columns of the sale and part of its history entry. The picture goes later to
`POST /receipt-photos`, named by the sale's key, one at a time and only when no record waits. The server
stores it only if its hash is the one in the sale. The tablet erases its copy once the server has it, when the
server says that it is not needed, or after 90 days.

**Rationale**: The history then proves which photo belongs to the sale (FR-035), and a slow upload cannot hold
back sales (FR-037). Sending needs only the tablet's token, as records do, so it goes on after sign-out.

**Alternatives considered**: The picture inside the record: 50 records with pictures are 15 MB. Keeping the
tablet's copy for the shift: a second place for personal data, needed only when offline.

## R13. Photos on the server

**Decision**: Files on a disk `receipts` under the data directory; `receipt_photos` has one row for each photo.
The daily task erases files of sales older than 90 days and notes when. From day 90 a photo is no longer
served, even if the server was off when it should have been erased. Owner and attendant get it only through
addresses with a policy.

**Rationale**: About 100 photos a day are 2.7 GB for 90 days, too much for the database file. The existing
check of free space covers the disk.

**Alternatives considered**: In SQLite: every backup copies gigabytes. The framework's public disk: no access
check.

## R14. Measure before building

| # | What | Decides |
|---|------|---------|
| M1 | Real codes of the owner's accounts (at least GCash, BPI, Maya and one business code), as screenshot and as photo of a stand | Whether R1 and R2 read them; whether the shown end of the account is one the owner knows; whether a second code of one account has the same parts 03 and 04 |
| M2 | The same codes with ₱1.00 put in, scanned from 30 cm with at least three other apps | Which take an amount. If one does not, nothing changes: FR-019 covers it |
| M3 | At least 30 photos of receipts from at least 4 apps, taken with the shop's tablet | The words in `ReceiptReader`, the reference form, and SC-008 |

Real codes and receipts are personal data: they stay in `data/` (not in git). Tests use made-up accounts and
numbers. M1 and M2 come before US1, M3 before receipt photos are used in the shop.

**M1 so far (2026-12-24)**: one real code, Maya personal (`PAPHPHM1XXX`), from a picture. Read; bank and account
name known, the name not hidden. Tag 27 has the account in part 04 and no part 03. The shown end is the end of
the mobile number printed with the code, so its owner knows it. With ₱1.00 put in, only 01, 54 and 63 change.

**M2 so far (2026-12-24)**: the same code in the look of R9, scanned by the owner with GCash.

| Field 01 | Amount | GCash |
|---|---|---|
| 11 | none | works |
| 12 | `1.00` (what Wattlark makes) | works |
| 12 | `1` | works |
| 11 | `1.00` | refused |

So an amount always goes with 01 = 12 (R8). The same text as `1.00`, drawn plain with less error correction,
was refused: the look with level H is a requirement, not only a matter of taste.

Paayo's trials with a personal Landbank code in this look (2026-10-20, its decision 0070): GCash, Maya and
Landbank read it with an amount. GCash and Landbank lock the amount; Maya lets the customer change it, so the
attendant still checks what was paid. Field 62 filled in nothing, so it is never added.

**Not measured**: a code of GCash or BPI, a business code, a photo of a stand, and a second code of one account.
US1 to US3 were built with this, because no result of the open codes changes the design: a code that is refused
shows its reason, and FR-019 covers an amount that an app does not take.

## R15. The number of a method without a code (2026-12-25)

**Decision**: `payment_method_versions` gains `number`, stored as typed without the spaces around it. A version has
either a code or a number, never both and never neither. The server checks the form: an optional "+", then 4 to 30
digits, with spaces and hyphens allowed between them, at most 60 characters in all. Changing the number adds a
version. Giving the method a code makes a version without the number. Two methods may have the same number.

**Rationale**: Everything of R3 then holds for the number too: AS6-7 (old sales keep the old number, the history
has both), R6 (a tablet that showed the old number) and R7 (tablets learn of it, and keep it for offline use,
AS6-8) need nothing new. A bank account and a mobile number have no common form, and no bank can be asked, so
the page only says that the number is not checked.

**Alternatives considered**: The number on `payment_methods`: it can change, and old sales need the old one. A
row in `payment_codes` without content: every reader of a code would need an exception. Only digits stored, with
the server's own spacing: groups differ between banks, and FR-040 says as typed. A name of the account's owner
beside the number: not asked for; the method's name is the owner's to choose.

## R16. Deleting a method ends its last version (2026-12-25)

**Decision**: Nothing is removed. Deleting sets `superseded_ms` of the current version and adds no next one; **a
method without a current version is deleted**. The history gets an entry `payment_method`, `delete` with who, when,
and the whole last version with its code. `sales_ledger` accepts an ended last version only with that entry, and
the entry only with an ended last version.

A sale may still arrive from a tablet that was offline. It is stored as in R6. It is marked `Made with a deleted
method` whenever its method is deleted, whatever its time: a deleted method had no sale when it was deleted, so
every sale it has came later. The mark takes the place of `Made with old details`.

**Rationale**: Constitution II allows no deleting, and an offline tablet may still send a sale that names the
version (AS9-8). Every list, the name check, the account check, the Counter and the app already ask for current
versions only, so AS9-1 and AS9-6 follow without a new condition, and every address that changes a method answers
`404` for a deleted one. Two reads need care, because they must also work for a deleted method: the page "Method
sales" takes the name of the last version, and totals already use the name of the newest sale.

**Alternatives considered**: Really deleting the rows: loses the proof, and an offline sale has nothing to name.
A `deleted` column: an exception in each query and in both unique indexes. Turning the method off and hiding it:
its name and account would stay taken.

## R17. When a method counts as used (2026-12-25)

**Decision**: One function, `services/method_use.rs`, answers which methods of a shop are used. A method is used
when one of its versions is named by a sale, voided or not, or by a record that waits for the owner's decision. The
list asks it to say `can_delete`. The delete action asks it again inside its own write transaction, and refuses
with `method_used`.

For waiting records it reads `data.version_id` of what the tablet sent, of any kind and also when the rest cannot
be read. A record that the owner refused does not count. Trying a code (US3) names no version in a sale, so it does
not count either.

**Rationale**: SQLite runs one write at a time, so a sale is either there before the check or comes after the
deletion and gets its mark (AS9-5, and the case of a method deleted while it is picked). One function means that
the page and the server cannot disagree for long, and that 014 has one place to add to: its `later_payments` also
name a version. A waiting payment of 014 is a waiting record and counts already.

**Alternatives considered**: A foreign key that blocks deleting: nothing is deleted (R16), and a waiting record has
no key. A "used" flag on the method: a second truth beside the sales.
