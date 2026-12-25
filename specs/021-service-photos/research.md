# Research: Photos and Names a Service Asks For

Answers for [plan.md](plan.md). The code was read on `master` at `9897c7f`, with the branches of 018 (packages) and
020 (shop icon) as they were on 2026-12-25.

## Findings

- The receipt photos of 015 are on `master`: the camera in the app, the making smaller (1600 pixels, 300 KB), the
  sealed file, the sender that waits until the records are gone, the disk outside the public folder, and the daily
  erasing. 015 holds one photo for each sale, and this feature needs several for each line.
- An item keeps its kind for ever (`kind_fixed` in `src/actions/catalogue_items.rs`).
- `sale_lines` has no rule against the same item on two lines. Only the app and the Counter join them.
- An order without a wash or a dry is not possible today: `actions/orders.rs`, a trigger, and the replay all start
  from the runs. An order with no runs would be read as "To fold".
- The search of the app's Queue already looks in the released orders of 30 days, and the web page can already load
  them on request.
- A form with files may be 16 MB and hold 20 files. More files need a setting for the whole server.
- 018 changes the lines of a sale (parts of a package) and the items of an order. 020 brings the checking of files.

## R1. Where the settings live

**Decision**: Three columns on `catalogue_items`: `asks_photo` and `asks_name` (`no`, `optional`, `required`) and
`tracked` (0 or 1). A check in the database keeps products and packages at `no`, `no`, 0, and `tracked` to services.
In Rust the choice is the enum `Asks`, ordered from `No` to `Required`. The defaults by kind (FR-002) are one
function, used by the form and by saving.

**Rationale**: They are facts of one item, changed with it and written to the change history as its other fields are.

**Alternatives**: A settings table (a join for three values); switches "asks" and "required" (allows "required but
not asked").

## R2. Changing a service to a product (AS1-6)

**Decision**: It applies in the form while the item is being added. When the kind changes to Product, the form says
"Nothing is asked for a product", and the saved item has no settings. A saved item keeps its kind, as today.

**Rationale**: The kind is fixed since 003, because sales, stock and counts are read by it.

**Alternatives**: Let the kind change (breaks 003 and the checks by kind).

## R3. A record says what the tablet asked for

**Decision**: Each line sent by the app, or each part of a package in it, carries what was asked when it was added:
`asks_photo`, `asks_name`, `tracked`. It also carries its photos and, when a required one is missing, the reason
`camera` or `space`. The server checks the record against these values and never against the settings of today:

- photo required, no photo and no reason: refused with `photo_needed`
- name required and no name: refused with `name_needed`
- more than 5 photos on a line, photos where none were asked, or `tracked` on something that is no service: refused as
  invalid

A record without these fields was made before the update and is read as "nothing asked". A name is always accepted.
The Counter has a connection, so it is checked by the settings of that moment.

**Rationale**: FR-020 and the edge case of a change during a sale need the settings of the tablet at that moment, and
only the tablet knows them. The server still refuses a record that breaks its own statement.

**Alternatives**: Check by today's settings (refuses true sales); keep every version of an item and send its number
(an extra table and a list on every tablet, for the same answer).

## R4. When a photo was taken

**Decision**: The tablet sends how long before the sale each photo was taken (`before_ms`, 0 to 24 hours), from the
clock that runs since the tablet started. The server keeps `taken_ms`, the time of the sale less that. Photos of an open
sale are only in memory (R10), so a restart of the tablet leaves none without its span. The time is as certain as the
time of the sale: where that says "Time not certain", so do its photos. Nothing more is stored for it.

**Rationale**: Principle II: the tablet's own date can be wrong or changed, and the time of a sale is already worked out
without it. The span is the one part that only the tablet knows, also when it is connected; the plan justifies it.

**Alternatives**: The tablet's date (not to be trusted); the time of the sale for all (says less than AS5-1 asks).

## R5. The photo as a fact, and the photo as a file

**Decision**: Two tables. `service_photos` is written with the sale, in the same save: sale, line, part, place 1 to 5,
fingerprint (SHA-256) and when it was taken. It is never changed or removed. `service_photo_files` is written when the
file arrives, and gets `erased_ms` once. The fingerprints are also in the sale's entry in the change history.

When the owner opens a sale, the server reads each file and compares its fingerprint. The page then says "The photo
taken for this sale", or that the file was changed.

**Rationale**: The first table answers how many photos a sale had, for ever (FR-018), and what is still missing
(FR-019). A file that does not match its fingerprint is not accepted (FR-016).

**Alternatives**: One table with an arrival time (a sale's row would have to change); reuse `receipt_photos` (made for
one photo of a payment, with other rules for keeping).

## R6. Sending photos

**Decision**: `POST /service-photos` with the sale's key and the file, by the device's token, as for receipt photos.
The server finds the row by the sale and the fingerprint of what arrived. The same picture on two lines of a sale is
sent once and serves both. The app's sender of 015 sends both kinds, after the records and one at a time.

**Rationale**: FR-009. A tablet whose attendant signed out, or which was removed, can still hand over its photos.

**Alternatives**: Photos inside the record (a sale of 1.5 MB would hold up the ones behind it).

## R7. Two sizes

**Decision**: The large one is made as in 015: longest side 1600 pixels, 300 KB, never enlarged, JPEG. The small one
has a longest side of 192 pixels and at most 20 KB. The server makes it from the large one when that arrives. The
tablet that took the photo makes its own from the same picture and does not send it.

**Rationale**: The small one needs no proof of its own, because it is always made from the proven one. 192 pixels is
sharp for 64 dp on the shop's tablet.

**Alternatives**: Send both (twice the requests, and a second thing to prove); shrink the large one in the list
(15 MB for 50 orders, against SC-009).

## R8. Hidden facts in a picture

**Decision**: In the app and at the Counter the picture is always decoded and written again, turned upright first.
Nothing but the pixels is carried over. Tests put a place and a device name into a picture and look for them in the
result.

**Rationale**: FR-024. The device's file itself cannot be cleaned on the server, because its fingerprint would change.
So the cleaning happens before the fingerprint is made.

**Alternatives**: Remove known fields (misses the unknown ones).

## R9. Files at the Counter

**Decision**: Two steps. A chosen file goes to the server, which checks it, makes it smaller and gives the smaller
picture back. Nothing is kept. The page shows it and sends it with the sale. It shows it as a `data:` address, because
the content policy of the pages allows no `blob:` pictures. The server then checks it once more, as one from a tablet,
and keeps the files after the sale is saved. A sale at the Counter holds up to 20 photos, 5 on a line.

The checking of 020 (first bytes, 10 MB, 50 megapixels, one at a time) is moved to a shared place. JPEG, PNG, WebP and
AVIF are taken. SVG is refused: it is a drawing and not a photo.

In the form of the sale the files are one list at the top, `photos[]`, and each line has the places of its own in it.
The framework takes a list of files at the top of a form and numbers in nested fields (its docs, `requests.md`); files
inside nested fields are not described there and are not used.

**Rationale**: A bad file is refused at once with the reason, while the sale stays open. Nothing is left behind by a
sale that is not finished, so there is nothing to clean up. 20 is the number of files one form may hold, and 20 × 300
KB is far below its 16 MB.

**Alternatives**: Send full files with the sale (five phone photos are over 16 MB, and a bad one would refuse the whole
sale); keep drafts on the server (a table and a cleaning job); shrink in the browser (FR-026 says the server does).

## R10. Photos on the tablet before the sale

**Decision**: Until Confirm, photos are kept in memory only, already made smaller. At Confirm the sealed files are
written first, and then the record and the rows of its photos in one save. Files without a row are removed at the next
start. If there is no room, the sale is recorded without them, with the reason `space`.

**Rationale**: FR-010 needs no erasing when nothing was written. This is how 015 records a receipt.

**Alternatives**: Write each one at once (files of left sales to be cleaned up).

## R11. Lines of the same item

**Decision**: Tapping an item that asks for a photo always makes a new line. The stepper on a line raises its count and
keeps its photos. When an optional photo was skipped, the new line joins an open line of the same item without photos.
Items that ask for no photo behave as today.

**Rationale**: AS2-5 without a question, and SC-003.

**Alternatives**: Ask "same or new line?" (one more tap for everyone).

## R12. One name for a sale

**Decision**: `order_names` becomes `sale_names`, keyed by the sale. The strictest choice over all items and parts
decides whether the name is hidden, offered or needed. Only the name of an order can be changed later, as today.

**Rationale**: AS3 also covers sales that make no order, and their name must be erased after 30 days as well.
Nothing is deployed, so the table is edited in place.

**Alternatives**: A name on the order and another on the sale (two places to erase).

## R13. Orders without laundry

**Decision**: A sale makes an order when it has a wash, a dry or a tracked service. `tracked` is copied to the sold
line, so turning it off later changes no order (AS1-8). The replay of 014 gets two optional parts:

- **laundry**, with the stages of today, only when there are runs
- **services**, with To do, In progress, Ready, only when something tracked was sold

The order is Ready when every part it has is Ready. Release and void belong to the whole order.

**Rationale**: One number, one release and one payment for one customer. Nothing changes for an order of laundry only.

**Alternatives**: Two orders for one sale (two numbers, against FR-022); a stage for each service (the spec says they
go together).

## R14. The steps of a service

**Decision**: Two new steps in `queue_entries`: `started` and `finished`, only on an order with a tracked service.
`finished` needs `started` before it. Undo takes back the last standing step of its own part; a release is over both,
so it goes first. A release before both parts are ready needs a reason, as in 014.

Rust and Kotlin work the stages out with the same cases, from `tests/fixtures/queue_orders.json`.

**Rationale**: AS4-2 and AS4-4. In an order with both, folding must not block taking back a Start.

**Alternatives**: Undo the newest step of the whole order (Start could not be taken back after a wash was packed).

## R15. Laundry, Services and Released

**Decision**: The app and the page split the list they already have. The app works out both stages of an order from
what was sold and its steps, as it does today, so there is no new list. The choice is shown when the shop has a
tracked service, or an order with one that is in the queue or was released in the last 30 days.

Released today is cut from the released orders. The app has 30 days of them already. The page gets today's with the
queue and loads the 30 days with Show earlier. "Today" is the shop's day, as on the page Released, which stays.

**Rationale**: No second answer to the same question, and it works offline (FR-023).

**Alternatives**: A list for each side from the server (an order with both would be sent twice).

## R16. How long photos are kept

**Decision**: One function says from when an order counts as settled: it left the queue and is paid. A void counts from
the void, and a sale without an order from the sale. Names and photos both use it, with the same 30 days. The daily
run erases the files and sets `erased_ms`.

On the tablet a photo goes when it was sent and its order is in none of its lists, or when the server says it is not
needed any more. An unsent photo of a sale without an order goes 30 days after the sale. A tablet without a connection
erases every other photo it has, unsent or small, 90 days after its sale at the latest, as 015 does with receipts. A
small one that was erased too early, of an order never collected, is loaded again with the next connection.

**Rationale**: FR-018 and SC-007 for a tablet in use. A tablet that never connects again cannot know of a release
elsewhere, so it has a last limit.

**Alternatives**: The tablet counts by itself for all (would erase the photo of an order that was never collected).

## R17. Who sees a photo

**Decision**: Photos are on a disk that is not public. The app reads them with the attendant's sign-in
(`WatchingTokens`, the same check as the queue, not counted as use). The web reads them with the session. The app's
address is for any attendant of the shop. The web's address is for the owner only, by `ServicePhotoPolicy`: the web is
the owner's, and an attendant's session there gets "not found", as another shop does. Answers say `no-store`.

**Rationale**: FR-017.

**Alternatives**: Signed addresses (work without a sign-in while they are valid).

## R18. Photos the tablet shows

**Decision**: Small ones of the orders in its lists are kept sealed, so the list works offline (AS4-8). Large ones are
loaded when opened and kept in memory only, except those the tablet took and has not sent yet. Without a connection
the app shows the small one and says "Connect to see it larger".

**Rationale**: 20 KB each is nothing, and 300 KB each for a month is not needed.

**Alternatives**: Keep all large ones (more customer pictures on a tablet than needed).

## R19. A camera that cannot be used

**Decision**: When the camera is refused or missing, or does not start, the app says so and offers "Record without a
photo". On the camera of a required photo there is also "The camera does not work", for a broken lens. The line is
then marked and shown to the owner with the sale. The mark goes away when a photo is taken after all.

**Rationale**: AS2-8. The app cannot tell a black picture from a broken lens, but the owner sees how often it is used.

**Alternatives**: Only when Android reports an error (a cracked lens would stop the shop).

## R20. What is built first

**Decision**: 021 is built after 018 and 020 are merged. The app version becomes 8 and older apps are asked to update.

**Rationale**: 018 changes the same lines and items (app version 7), and 020 has the file checks.

**Alternatives**: Build now and merge three branches over the same files.
