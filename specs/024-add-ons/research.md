# Research: Add-ons

Findings from the code on 2026-12-27, then the decisions R1 to R16.

## Findings

- All 17 migrations are in the released tag `v0.1.0`. So every change is a new migration, and none may be edited. No
  test runs `migrate` on a file of an earlier version yet; those of 017 test only the rebuild command.
- A migration written for a transaction runs in one, with its own row in `migrations`. Without foreign key checks a
  table can be rebuilt with `without_foreign_key_constraints`; this feature does not need that.
- `sale_lines` checks that a line's total is quantity × price. An add-on's money can therefore not be in its line.
- `src/models/sale/sold_items.rs` turns the lines of a sale into sold items. Stock, orders, totals and photos read it.
- One order has one sale (`orders.sale_id` is unique), and about 25 places read `order.sale_id` or `order.key`.
- `later_payments` has a trigger: a payment is the whole total of one sale. `receipt_photos` has one row for a payment.
- `audit_log` and `phone_records.held_reason` limit their words by a `CHECK`. A new word would rebuild tables that hold
  the whole history.
- `sales_ledger` compares a sale's history entry with its rows exactly. A new key may be in it only when there is
  something to say, or every old sale fails. Photos and parts do this today.
- A single item is known by its line, its part and its number (`SoldPlace`), in the app and the photos (021).
- The tables of 018 allow services in a choice; only `actions/package_parts.rs` refuses them.
- Neither Sell nor the Counter has a search today. 025 adds one.
- The Counter's hook `useSaleLines` gives each single item an id that stays, which add-ons can hang on.

## R1. The Sold setting and One only

**Decision**: An append-only table `item_ways`: item, from when, `sold` (`alone`, `add_on`, `choice`) and `one_only`. The
latest row counts. An item without a row is sold on its own, and is One only when it is a service.

**Rationale**: FR-023 asks what was right at an earlier time, so the past must be there. No row of `catalogue_items`
changes, so the update has nothing to carry over.

**Alternatives considered**: Two columns on `catalogue_items`, with the past read from the history: the history is for
people and for proof, and nothing else decides by it.

## R2. Which add-ons an item offers

**Decision**: `add_on_sets` and `add_on_set_items`, append-only, like `package_parts` (018 R1). A save with a difference
writes a new set, which may be empty. Retired add-ons stay in the set and are left out when it is given out.

**Rationale**: Put back, an add-on is offered by the same items again (AS1-7) without anything being stored twice. The
order in the set is the order on the screen.

## R3. What a sale keeps

**Decision**: A new append-only table `sale_add_ons`. Each row belongs to a line and to one number of it (`piece`), with
the name, kind, quantity, price, `tracked` and photo setting as sold. A sale's total is its lines plus its add-ons. In
the history entry of a sale, each line has `add_ons` only when it has some.

**Rationale**: The line stays as it is, so its price, its parts and every old sale stay right (FR-014, FR-019).

**Alternatives considered**: An add-on as a sale line that names another line: every reader of lines would take it for
an item of its own, and Sell, the Queue and the totals would each have to know better.

`SoldItem` gets `taken_with`, the line and number it was taken with. Stock, orders and totals so read add-ons without a
new path. The shares of a package (`shares.rs`) read only the line and its parts and never see them (FR-022).

## R4. The strictest photo setting

**Decision**: For one single item the setting is the strictest of its own and of its add-ons: required, optional, no. It
is worked out by one function in `asks.rs` on the server and `Asks.kt` in the app, from the same examples. The photos
belong to the line and number, as today. For a package with its own add-on, the single item is the package itself: line
and number, no part. The reason for a missing photo is on the line or part when that itself requires one, as today; else
on each add-on that does, also when the line only offers a photo. `sale_photos.rs` checks what was taken against the
strictest setting, also for the line of a package.

The trigger `service_photos_of_an_item` stays: it looks only at the number of the single item.

## R5. Checking a sale

**Decision**: `actions/sale_add_ons.rs` compares each line's add-ons with the sets, ways and prices:

| Case | Attended | Waited |
|---|---|---|
| fits now | stored | stored |
| fits only an earlier time, before the sale | `409 price_changed`, naming what changed | stored |
| fits no time before the sale | `409 price_changed` | held |

Price, set and ways are each looked up on their own, as prices and parts are today. A line that is Add-on only or Choice
only is refused the same way. In a held record the reason is the existing `unknown_parts` (or `unknown_price`); the exact
words are worked out from the record when it is shown, as the wrong part is today.

**Rationale**: No released table with a list of words is rebuilt.

**Not refused, but shown**: the same One only add-on twice through two sales, when the second one waited on a tablet
(R8).

## R6. The order, and add-ons made later

**Decision**: An extra sale is an ordinary sale without lines, with `sale_add_ons` that name lines of the first sale, and
one row in `order_additions` that names the order. `orders.sale_id` stays the first sale. `models/order.rs` gets
`sales()`: the first and the extra ones. Every place that asks "the sale of this order" either means the first one (name,
number, photos) or all of them (money, services, what was bought, voids). The list of places is in data-model.md.

**Rationale**: Money, shift, void and payment work for the extra sale as for any other, because it is one.

**Alternatives considered**: A new line in the first sale: recorded sales never change (constitution II). A new kind of
record for it: a second way to pay, void and total the same thing.

An extra sale may always be paid later, also when none of its add-ons is tracked: the order is there to be paid. The
rule of today, that only a wash, a dry or a tracked service can be paid later, is for a sale without `order`. An extra
sale never makes an order of its own.

The app sends it as a record of kind `sale` with `order` and `add_ons` and no `lines`. When the order was made on the
same tablet and is not sent yet, `order` is its sale's record key, as for steps in the Queue.

## R7. Ready again

**Decision**: The replay (`order_replay`, in Rust and Kotlin) gets the times of the live additions. One counts when the
add-on or its single item is tracked. If the services were Ready at that time, they are In progress from then on. If the
order had no tracked service, a tracked add-on starts one as Waiting. No entry is written in the Queue.

**Rationale**: A state that is worked out follows by itself when the extra sale is voided: without the addition, the
earlier Finished counts again. The shared examples (`queue_orders.json`) keep both programs equal.

## R8. Extra sales that come late

**Decision**: Attended, an order that was released or voided is refused with `409`, and the app shows the order as it is.
Waited, the sale is stored with a `reason` in `order_additions`: `released`, `voided` or `repeated`. `queue_checks` lists
these with what it lists today, on the Queue page of the owner.

**Rationale**: Money was taken, so it is never dropped (FR-037). The place where the owner looks at what tablets did
without a connection exists.

When the order's own sale is held, the extra sale waits for it (`waits_for_held`), as steps do today.

## R9. One payment for several sales

**Decision**: One row in `later_payments` for each sale that is owed, all in one transaction. The first row is the
payment as it was made, with reference, photo and amount read. The others name it in a new nullable column `with_id` and
have neither reference nor photo of their own. Each amount is its sale's total, as the trigger demands. The record says
which sales it pays (`sales`); without it, it is the first sale.

- An undo is asked for the first row and covers all of them. Asked on the card of another sale, it goes to the first
  row.
- Today a payment finds its undo by its own id. `Payments::of`, `UndoHistory::of`, `money_taken` and the query of
  `unpaid_orders` therefore look it up by `with_id`, when there is one. Sums still add up rows.
- Each further row has a key of its own, made from the first key and its sale (data-model.md), so that sending the
  record again finds all rows.
- One of the sales can be voided. Its row no longer counts, the others do. The payment is voided only when no row
  counts.
- A reference is in use as long as any row of its payment counts, not only the first one.

**With 026**: `payment_rows` reads a payment and those `with` it as one: one row, the amount added up, one tick, one
receipt. Its details belong to the first row. The receipt is compared with the sum of all rows, because that was paid;
totals add up only the rows that count. Its name and what was sold are those of the order, with the add-ons. Whichever
feature is built second does this; both tasks lists name it.

**Alternatives considered**: One payment row for the order, with its sum: the trigger, the shift totals and every sale
card count money by sale.

## R10. Voids

**Decision**: A request for the first sale names the live extra sales. Approving writes a request and a decision for each
of them in the same transaction, by the same person and with the same reason; one that was already waiting is decided.
Declining touches only the first. A void of an extra sale is an ordinary void.

**Rationale**: `void_requests` and `void_decisions` belong to one sale each. Everything that reads them stays right.

## R11. Retiring and changing

**Decision**: One function `offers_of(item)` answers which items on sale offer it and which packages have it in a choice.
The retire dialog, the refusals AS3-4 and AS3-5, and "cannot be sold yet" in Prices all ask it.

An item whose Sold setting changes together with others in one save is not a case: a form saves one item.

## R12. A choice with services

**Decision**: `package_parts.rs` allows products and services in a choice, at least two in all. The table allows it
already. A picked service carries `tracked` and its photo setting into `sale_line_parts`, as a fixed part does.

When a pick changes to one that asks for no photo, or the last add-on that asked for one is taken off, the photos of
that single item are erased after a question, by the rule that removing an item has today.

## R13. One way of picking

**Decision**: One tile and one sheet in each program, made here for choices and add-ons and used by 025 for values:

- App: `ui/components/PickTile.kt`, `PickTiles.kt`; `ui/sale/ChoiceTiles.kt`, `AddOnTiles.kt`. `PickSheet` and the chip go.
- Web: `components/pick/PickTile.tsx`, `PickTiles.tsx`, `PickDialog.tsx`; `ChoicePick.tsx`, `AddOnPick.tsx`. `Choice.tsx`
  goes.

The grid is as many columns of about 110 as fit, at least three. At a font size of 150 % and more it is two, with the
words below growing. On the web the tiles are shadcn `ToggleGroup` items (choices: one; add-ons: several), in a `Dialog`
from 768 px and in a `Sheet` from the bottom below that. No new package.

## R14. All, and the numbers

**Decision**: What All does is a pure function on the line's single items: `give(add_on, onHand)` and `takeAll(add_on)`,
in Kotlin `sale/AddOns.kt` and TypeScript `lib/addOns.ts`, tested with the same examples
(`tests/fixtures/add_ons.json`). The state "3 have it" comes from the same place, and so does the limit: a sale has at
most 200 rows of add-ons, one for each single item and add-on. What would go over it is not given, with words on the
tile.

**Rationale**: Three programs show it or check it. The server reads the same file for its own check of a sale.

## R15. Units on hand while selling

**Decision**: Add-ons count in the same place as lines and parts: `OnHand.kt`, `unitsLeft.ts` and, for records that wait
on the tablet, `ShownFigures.kt`. The server's refusal in `sale_stock.rs` reads sold items (R3).

## R16. The update of a shop in use

**Decision**: One new migration, `…_create_add_on_tables.rs`. It makes five tables, adds two nullable columns and makes
three triggers again (data-model.md, "Changed tables"). It changes no row.

A new fixture, `tests/fixtures/shop_0_1_0.sql`, is a dump of a small shop made by the program of tag `v0.1.0`: prices,
packages, sales with every kind of line, orders, later payments, stock, voids, held records, a method that was renamed
and one that was deleted, two payments of one sale, an undone one, numbers read and corrected, an amount read that
differs, two references that differ only in capitals, photos here and erased, and its `migrations` table.
`tests/common/shop_0_1_0.rs` loads it, runs `migrate`, and compares prices, units, totals, orders and the check of the
history before and after. The first of 024 and 026 that is built makes both files; the others use them.

**Lowest app version**: the server asks for the version that has add-ons. Which number that is, is known when it is
built: the next one after the app of the feature delivered before.
