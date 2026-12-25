# Research: Packages

Read for this: the price list, sales, stock, orders and history check on the server; the price list, Counter, Queue
and Item totals pages; the app's Sell, Shift and Queue screens and its kept records.

## Findings

- Everything that asks what was sold reads the sale's lines by itself: orders, runs, stock, the queue, the history
  check, totals. A package hides its items from all of them.
- An item already has what a package needs: a name used once in the shop, prices with a history, a colour, retiring,
  and a place on Sell. Its kind can never change.
- The stock reverses a void by reading the sale's own entries, so it needs no change for packages.
- A sale line in the app and on the Counter is found by its item alone. Two of one package with different picks would
  become one line.
- An app that meets an unknown kind rejects the whole price list and keeps the old one, without saying so.
- The queue in the app has only counts of washes and dries. The web already has the name of each.
- The Shift tab's rows cannot be tapped. The tablet already has every line of the shift's sales, also of those that
  wait. It has no lines for an earlier shift's order that was paid in this one.

# Decisions

## R1. One list of sold items

**Decision**: `SoldItem` (in `models/sale`) turns the lines of a sale, or of many at once, into what was really
sold. A line that is no package is one; a package gives one for each part, quantities multiplied. The order is line,
then part, and runs are numbered in it. Orders, runs, stock, the queue's names and By item read this list and nothing
else.

**Rationale**: A package then acts like the same items sold alone (FR-014, SC-004) because the same code runs on the
same list. The app numbers the runs of a waiting order by the same rule, so its numbers match the server's.

**Alternatives**: Storing hidden sale lines for the parts: every sum of lines would have to leave them out. Teaching
each reader about packages: six places to get wrong.

## R2. A package is an item of the price list

**Decision**: A fifth kind, `package`, in `catalogue_items`. The server sets its icon; the owner chooses the colour.
It has no unit, stock or machine. A sale line of kind `package` has the package's name and price as any line does.

**Rationale**: Names, prices, retiring, history, the price check and the total of a sale work as they are.

**Alternatives**: A table of packages: a second copy of all of that, and sale lines that point to one of two tables.

## R3. Contents are versions, like prices

**Decision**: `package_parts` and `package_part_items` are append-only. A save that changes the parts writes a new set
with one `from_ms`; the newest set is the present one. Price and parts are kept apart, so changing one leaves the
other (FR-005). A second change in the same millisecond gets the next one.

A fixed part has one item. A choice has a name, two or more products and the usual one. An item can be in one fixed
part only, because two would only be a quantity written twice; it can also be in a choice.

**Rationale**: "Did the package have these parts then?" is one question to one table, which FR-026 needs for sales
that arrive late.

**Alternatives**: Changing rows in place: a late sale could not be checked. Parts as JSON on the item: the database
could not keep them to the shop's items.

## R4. What a sale sends, and when it is refused

**Decision**: A package line sends `parts`: item and quantity, in order, with the pick for a choice. The server
compares them with the set.

- Online they must fit the present set, or the sale is refused as `price_changed`, the code the app and the Counter
  already have for a changed price. Both load the list again and show what is different (FR-016).
- A sale that waited must fit any set from before it was made. If none fits it is held as `unknown_parts`, and the
  owner can accept it, as with `unknown_price`.

A pick that is no longer in its choice is shown as `Choose detergent`, and the sale cannot be recorded until one is
picked.

**Rationale**: The attendant and the owner cannot send anything the owner did not set (SC-008), and the server needs
no trust in the screen.

**Alternatives**: Sending only the picks: the server could not tell that the fixed parts changed. Sending the set's
time: true for the tablet, but says nothing when it does not match.

## R5. The sale keeps its own copy

**Decision**: `sale_line_parts` stores each part as sold: item, name, kind, quantity, the item's own price then, and
the choice's name. For a sale that waited, the price is the one at the time it was made. An item that had no price
yet gets its first one: in a sale the owner accepted, or in one made before a rebuild and sent after it.

**Rationale**: FR-015 and SC-006. Sheets, totals and the queue read the copy, never the price list.

**Alternatives**: Pointing to the set: names would change with the item, and accepted sales with unknown parts have no
set.

## R6. A package's money over its items

**Decision**: Worked out when a page asks, never stored. The line's amount is split by own price times quantity;
centavos left over go to the largest remainders, the first part first. An unpaid sale's shares are unpaid as a whole.
One pure function, tested with generated packages. The app has the same one for the sheet of a sale, which must work
offline, tested with the same examples; for it a sale's parts carry the items' own prices of that time.

**Rationale**: The shares always add up (FR-024, SC-005), and the same sale always gives the same shares.

**Alternatives**: Splitting one package and multiplying: the rounding repeats with each package. Storing shares: a
stored number that nobody was charged.

## R7. Stock

**Decision**: One `sold` entry for each product part, in the save of the sale, with `sale_part_id` pointing to the
part. The stock page reads `Sale, in Full` from the copy. Voids need no change.

A product's page says so, and nothing else about stock differs: low and below zero work from the entries.

**Alternatives**: One entry for each product of the sale: could not name the package.

## R8. The line, and changing a pick

**Decision**: On both, a line is found by its item and its picks. Tapping a package adds one with the usual products,
to the line that has them if there is one. Changing a pick changes the whole line; if another line then has the same
package and picks, they become one. Two loads with different products are: tap, change the pick, tap again (AS3-6).

In the app the pick is a chip under the name, and opens a sheet of the choice's products with units on hand. On the
Counter it is a shadcn `Select` with the same words. Fixed parts are text.

**Rationale**: One tap for the usual case and two more for another product (SC-002). No question at every sale.

**Alternatives**: Asking for the picks when the card is tapped: a question at every sale. A separate line for every
package: long sales, and the stepper would have no use.

## R9. The form's sum

**Decision**: The page adds up the parts from the prices it has. The price field follows the sum until the owner types
in it; `Use ₱140.00` puts the sum back and lets it follow again. When editing, it follows only if the saved price
equals the sum of the saved parts at the start. The server stores what is sent and never works out a price.

**Rationale**: It is what the owner asked for: a help while typing, and nothing saved before Save (FR-004, FR-005).

**Alternatives**: Storing "follows the sum": the price would change without a save.

## R10. The sale's sheet

**Decision**: Tapping a row in the Shift tab opens it, drawn from the lines the tablet has. The menu button stays.
Not paid rows find their sale in the shift; one that `sales[]` does not have (the owner's, made without a shift)
brings its own, as `earlier[]`. Each `earlier` payment brings its sale, so it opens offline too. Only a payment taken
without the server for an order of an earlier shift has no lines yet; its sheet says that it needs the connection.

**Rationale**: No new request, and the same sheet for all (FR-021, SC-007).

**Alternatives**: Asking the server when tapped: slower, and useless without it.

## R11. Which wash

**Decision**: The app's order gets `items` in the order of R1: item, kind, name, quantity, the package's name and the
line that it was. It replaces the two counts, which the app works out. The nth wash of the list is run n.

- The list says the names of the washes and dries that are not done yet, `Hot wash, 2 × Dry`.
- An order with several loads says each load's names beside its buttons, so pressing one says which wash it is.
- Right after a sale no load is chosen yet. If the waiting washes have different names, the app asks which one first,
  then the machine. The same goes for dries when there are only dries.

**Rationale**: It asks only when there is something to tell apart (FR-030), and adds no tap to an order with loads.

**Alternatives**: Asking every time: a question with one answer. Names on the runs only: services and products of
AS7-2 would be missing.

## R12. The picture

**Decision**: One new drawing, `package`, a tied parcel, in `resources/pictures/items.json`, which the site and the app
both read. It is no choice for services and products. The colour is one of the 13, suggested as for a product. Its
plain picture, on both, is `package` in colour 7. In the app's look, package cards on Sell are as wide as those of
washing and drying, two in a row, with the picture in the package's colour.

**Rationale**: Contents need the width; the small cards have room for one word. The drawing and `Packages` above them
tell them from machines (FR-027).

**Alternatives**: The pictures of the items together, as a sale's picture on the site: at 44 px four of them are not
readable, and two packages would look the same.

## R13. Order on the lists

**Decision**: `ItemKind::place()` puts packages after washing and drying, before services and products. The price list
of the app and the Counter follow it. The app gets a section and a chip `Packages` there, both only when the shop has
one. Prices stays sorted by name, with the contents and what they cost separately under a package.

**Alternatives**: Sorting by what sells most: the cards would move.

## R14. Item totals

**Decision**: `view=sold` (first) or `view=items` in the address, as a toggle beside the days. As sold has a row for
each item sold alone and for each package; a package row opens to its items with how many and their share, marked
`Worked out, not charged`. By item adds the parts to the items' own rows. Both sum the same sales in one pass.

**Alternatives**: Two pages: the days would have to be set twice.

## R15. The app's version, and 017

**Decision**: The lowest app version goes up by one: 7, after 017's 6. An older app is asked to update before it can
meet an unknown kind; what it still had to send stays and is sent after (013). If 018 is built before 017, the numbers
change places, and 017's list of tables gets the three new ones.

**Alternatives**: Leaving packages out for old apps: the attendant could not sell what the owner put on sale.

US4 and US7 need no package and can be built first.
