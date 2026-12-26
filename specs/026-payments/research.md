# Research: Payments

Findings from the code on 2026-12-27, then the decisions R1 to R15.

## Findings

- A payment is stored in one of two tables: `sales` (paid at once) or `later_payments` (014). Both are append-only, so
  nothing can be filled in later in their rows.
- `money_taken` is the one source of every total. It knows why money does not count: voided, undone or second payment.
- A shift's total leaves out what was taken after it closed. An owner's sale can count in another shift than the stored
  one (`shift_places`). Both are worked out in Rust, not in SQL.
- References are compared exactly in five places: `sale_payments` and the two held resources on the server,
  `WaitingSales` and `TakenReceipt` in the app. A typed space or hyphen is refused by the server today, and a typed
  hyphen by the app.
- The app keeps nothing of the text it reads but the number and the amount. Records are stored as sealed JSON and
  rebuilt when sent, so an optional new field needs no change of the app's database.
- `/shops/{shop}/payments` is the address of Setup, Payments.
- Nothing on the site uses `cursor_paginate` or `<InfiniteScroll>` yet.
- `cursor_paginate` refuses a query with a `union`, but takes a raw table expression that contains one. Tried on
  2026-12-27 with 20,000 made-up rows in two tables, debug build: slowest page of 50 4 ms, search for a part of a
  number 10 ms, counting those without a tick 12 ms, and every row came exactly once. The real query joins more, so
  SC-007 is still tested.
- A sale's history entry is compared with its row (`sales_ledger`). New data must be in the entry only when it exists,
  or every old sale would fail the check. Photos and parts are done like that today.
- A rebuild (017) stops at a table that is in neither of its two lists.

## R1. One list from two tables

**Decision**: One SQL expression, `PAYMENTS`, in `services/payment_rows.rs`: `UNION ALL` of both tables with the same
columns, joined with the method, the receipt details and the latest received entry. `payment_rows::of(shop)` gives it as
a query builder over a typed row. The key of a payment is the id of its later payment, or of its sale when paid at once.
Order: `ts_ms`, then `id`, both descending.

**Rationale**: Nothing is copied, so nothing can differ from the sales, and payments from before are there at once.

**Alternatives considered**: A table of payments filled at each sale: a second copy to check and to fill for old sales.
A database view: the same SQL, but a later migration that rebuilds `sales` would have to drop and make it again.
Merging two lists in Rust: a cursor of our own.

## R2. Infinite scroll

**Decision**: `payments => inertia::scroll_with(…cursor_paginate(50))`, and `<InfiniteScroll data="payments"
preserveUrl onlyNext>` around the table, with `itemsElement` on the body. The rows of a page become resources with
`into_items` and `map` by id. The filters are the only things in the address. `loading` shows the row that says so, and the
end of the list its last line. When a request fails, a line with **Try again** calls `fetchNext`.

**Rationale**: Decided by the owner. A cursor names the last row and not a number, so a new payment or a tick does not
move the following ones: none is shown twice or left out. `preserveUrl` keeps a cursor out of the address, so a reload
starts at the newest.

Coming back (AS1-12) relies on Inertia restoring the loaded props and the scroll place of `scroll-region` in
`AppLayout`. This is not tried yet, and is the first browser test. If the props are not restored, the page keeps them
with `useRemember`.

## R3. What does not count

**Decision**: `money_taken` gets `left_out(shop)`: the keys of all payments that do not count. It reads only sales with
an approved void, payments with an approved undo and sales with several payments, and asks the rule that exists. The list
query excludes these keys where it filters or adds up.

**With 024**: one payment of an order can have a row for each of its sales (024 R9). They are one payment here: one row
in the list, with the sum of what was paid, found by the reference of the first. Totals leave out only the rows whose
sale is voided; the payment itself is voided when no row counts. Whichever of 024 and 026 is built second does this.

**Rationale**: The rule stays in one place. These payments are few, also with 20,000.

**Alternatives considered**: The same rule in SQL: two rules that must stay equal.

## R4. Totals and the narrowing to a shift

**Decision**: Plain days (`from`, `to`) mean the day of the payment and are filtered in SQL. A shift, a day with no shift
and a period of shifts use `Within::taken` as today: its payments become a list of keys for the same query. Totals are
summed in SQL over the same filter without what does not count, one row for cash and one for each method, under the name
the method has now, or its last one if it was deleted.

The list of keys is one bound JSON value and not one parameter for each key, because SQLite takes at most 32,766
parameters and a period of shifts has no limit. The function that reads it is the only place where SQLite and PostgreSQL
differ.

**Rationale**: The links of the shift pages keep adding up to the figure they were opened from (FR-007). A test compares
both over generated days, as 015 R10 does.

## R5. When two references are the same

**Decision**: `support/reference.rs` has `key(text)`: without spaces and hyphens, in capitals. A reference is valid when
its key is 6 to 32 letters and digits and the text is at most 64 characters. It is stored as typed, without spaces at
the ends. SQL uses the same as an expression, with an index on it for both tables. The app has the same function in
`ReferenceNumber`. Both read `tests/fixtures/references.json`, and one server test compares the SQL with `key`.

**Rationale**: An index on an expression covers all old payments without changing them. SQLite and PostgreSQL both have
it.

**Consequence**: A number that is only spaced or capitalised differently from what was read is no longer "corrected".

## R6. Where the details are

**Decision**: A new append-only table `receipt_details`, one row for a payment at most, written with it. The same data is
in the history entry of the sale or payment as `receipt`, only when there is some. The amount stays where it is
(`amount_read_minor`).

**Rationale**: Two tables would each need nine columns that are empty for cash and all old payments.

The fee and whether the payment is complete are stored too, because the server decided with them. No page shows them as
a detail (FR-019). The mock-up shows a fee; the spec goes first.

## R7. What does not fit

**Decision**: What depends on the receipt and the payment alone is decided once, when the payment arrives, by
`services/receipt_checks.rs`: `account_fits` and `date_fits` (yes, no or cannot be said). What also holds for old
payments, or depends on another payment, is worked out in the list query: the amount, the same reference, the same
InstaPay number. `payment_rows` has one condition `needs_a_look`, and the words come from `resources/payment_doubts.rs`.

| Reason, the most important first | Rule |
|---|---|
| Failed or processing | the receipt says so |
| Amount | differs from the payment, and not only by the fee |
| Account | R8 |
| Same number | another payment that counts has the same reference by R5, or the same InstaPay key and not another day |
| Date | more than 24 hours older or 15 minutes later; without a time: before the day 24 hours earlier, or after the day of the payment; nothing when the payment's time is uncertain |

**Rationale**: Old payments get their marks without a new row, and the mark for the same number goes by itself when the
other payment is undone (edge case).

**Alternatives considered**: Storing every reason: needs history entries for old payments and an answer to an undone
other. Working out all of it each time: the count on the tab would read every receipt on every page.

## R8. Comparing accounts

**Decision**: The receipt's account is kept as printed, with every sign for a hidden digit as `*`. The text decides
its kind: a mobile number (`09…`, `+639…`, `639…`) or an account.

- Both mobile numbers, or both accounts: every digit shown must fit, from the end and from the start.
- Fewer than 3 digits shown, or one of each kind: cannot be said.
- The name is shown and never compared, because receipts hide letters.

The server and the app both decide, by the examples in `tests/fixtures/receipt_checks.json`. The app gets the account
as a new optional field of the method; it does not read the code for it.

**Rationale**: SC-006 allows one wrong mark in 30. Unsure means silent.

## R9. The rest of the text

**Decision**: The lines as read, up to 20 KB, travel with the photo as a third, optional part of the upload. The server
stores them as a file beside the picture, `….txt`, and `erase` deletes both. In the app they are a sealed file beside
the sealed photo, deleted with it. No page and no API gives them out.

**Rationale**: A deleted file is gone, while a text in the database could stay in its free pages. The app's database does
not change.

## R10. Received

**Decision**: A new append-only table `received_entries`; the latest one counts. `PUT /payments-taken/{payment}/received`
with `received: true` or `false`. The same value again adds nothing. In the history: entity `payment`, action `update`,
with the entry's id in the data. `sales_ledger` checks the table.

**Rationale**: `audit_log` limits its entities and actions by a `CHECK`. This pair is allowed and unused, so the table
that holds the whole history need not be rebuilt in shops that are in use.

On the page the tick is a local value over the loaded row, sent with `only: ['totals', 'paymentsToCheck']`. So the row
stays in its place (AS3-8), and an error of any kind takes the local value back (AS3-7).

## R11. One payment, the same everywhere

**Decision**: `PaymentResource` replaces the payment fields of a sale and `PaymentInfo`. A sale has `payments`, also when
it was paid at once. `PaymentLine` (sale card) and `PaymentRow` (list) both show `PaymentNote` and open the same
`PaymentSheet`. In the list, Next beyond the last loaded row calls `fetchNext` and opens the row that comes.

**Rationale**: FR-010 asks for one look, so there is one component. All data of the 50 rows is there, so Next needs no
request but the picture.

## R12. Address

**Decision**: `GET /shops/{shop}/payments-taken`. `/methods/{payment_method}/sales`, its page and its resource go. The
photo addresses stay.

**Rationale**: Setup has `/payments`. "Money taken" is the term of the code.

## R13. The count on the tab

**Decision**: A shared prop `paymentsToCheck`, lazy like `pendingVoids`, for the owner only: a count with
`needs_a_look` and no days.

## R14. Reading more from a receipt

**Decision**: `ReceiptReader` stays the entrance and gives a `ReadReceipt` with details. Each detail has a reader of its
own that gets all lines and answers with one value or none: `ReceiptAmount`, `ReceiptDate`, `ReceiptNumbers`, `PaidTo`,
`ReceiptState`. Two different answers mean none. Labels are lists in one file, `ReceiptLabels`.

- Money received (Maya "Received money from", AS5-5): `PaidTo` answers none.
- A date in digits only is taken when it can be read in one way.
- Tests use made-up receipts in the layouts seen (`tests/fixtures/receipt_texts.json`). Real ones stay in `data/`.

**Rationale**: Each bank has other labels. A new one is a line in a list and an example.

**Open until measured**: SC-005 and SC-006 need 30 real receipts of 4 apps (quickstart M1). If a detail stays below its
limit, it is left out and the rest is delivered.

## R15. Search

**Decision**: `services/payment_search.rs`. The typed text becomes a key (R5) of at least 4 characters. A payment is
found when the key of its reference, or its InstaPay number, contains it. If the text is only digits and longer than
six, a payment is also found when its `instapay_key`, or the key of its reference, is the last six of them.

**Rationale**: `0004051862093` and `862093` find each other in both directions (AS4-2). When only an InstaPay number is
on the receipt, the app sends it as the reference and as `instapay`, so the same rule holds. Payments from before have
no InstaPay number of their own, but the app often took it as the reference. So a reference of exactly these six digits is
found too.

**Alternatives considered**: Comparing the last six digits of longer references too: two main references that end alike are
not the same.
