# Research: What a service uses

Findings from the code on 2026-12-27, then the decisions R1 to R11. 024 and 025 are built first; what they add is taken as
there. A variant is an item of the price list (025 R1).

## Findings

- `actions/sale_stock.rs` lists the products of each line, checks them against what is on hand, and skips the check for a
  sale that waited on a tablet.
- `stock_entries` refuses update and delete. Its types are in a `CHECK`, and `sold` is tied to `sale_id`, so a new type
  needs the table made again (025 R11 for how).
- Each entry of a sale or a void is in the history entry of that sale or void, under `data.stock`. The check compares
  them.
- A product's price is read as if there were always one: in the catalogue answer (`price_minor` is not empty in the app),
  in the value of missing units, on Prices.
- `item_ways.sold` (024) allows `alone`, `add_on` and `choice`.
- `catalogue_items.active` has no past. When an item was retired is only in the history.

## R1. What an item uses

**Decision**: Append-only sets, like the parts of a package: `use_sets` (item, from when) and `use_set_items` (product,
amount, `paused`). The set of a sale is the last one that began at or before it. Each variant has its own set, written
together in one save. An amount of 0 is not stored: the product is not in that variant's set.

**Rationale**: FR-004, FR-020 and AS7-2 ask what was set at a time in the past.

**Alternatives considered**: One set for the family with amounts by value: a sale would have to look up the family as it
was then.

## R2. A product that is retired and put back

**Decision**: Retiring a used product writes a new set for each item that uses it, with that product `paused`. Putting it
back writes sets without the pause. A paused product is not taken and not shown as used.

**Rationale**: `active` has no past, but a sale made offline before the product was retired must still take it. The
pause also remembers whom to give it back to (AS1-6). For that a save of the uses while a product is paused carries its
paused row over.

## R3. Left out in a package

**Decision**: Append-only `left_out_sets` (package, from when) and `left_out_items` (part, product). A part is named by its
item, a pick as well. What is not named is used, so something new in a part counts at once.

**Rationale**: The form of the part names the package before that happens (FR-003). Sets by item, not by row of
`package_parts`, stay right when the package gets new parts.

## R4. Used, as a type of stock entry

**Decision**: `stock_entries` gets the type `used`, with `sale_id`, `used_by_id` and `used_by_name` (the item, as sold). One
entry for each product and item of a sale, with the sum. `voided_back` gets `puts_back_id`, the entry that it undoes;
empty for those made before.

**Rationale**: FR-011 asks for sale and item, and AS5-2 for the sum of each service. The reference lets "used" and "sold"
each be counted without what was voided, and proves that exactly what was taken came back.

**Alternatives considered**: One entry for each single item sold: ten washes would make ten entries that say nothing more.

## R5. What a sale uses

**Decision**: One pure function in Rust (`services/uses.rs`) and Kotlin (`sale/Uses.kt`), and in TypeScript for the Counter
(`lib/uses.ts`): from the items sold, with parts, picks and add-ons, the sets and what is left out, to a list of product,
item and units. Shared examples in `tests/fixtures/uses.json`. The server uses the sets of the time of the sale.

## R6. Selling and too little

**Decision**: `sale_stock::check` stays as it is and looks only at what is sold (FR-014). What is used is saved without
a check. Both kinds of entry are written in the transaction of the sale, sold first. The app and the Counter work out
two figures. **Left to sell** is on hand less what this sale sells: every limit asks only it, so what is used never
stops a sale (AS2-9). **Left after uses** also takes off what the function of R5 gives: the cards show it, and below
zero it warns.

For the next sale, what is on hand counts everything, so a product below zero cannot be sold (AS2-8).

## R7. Not sold

**Decision**: `item_ways.sold` gets the value `not_sold`, for products only. No price is asked for or shown; old prices
stay in the past. `price_minor` in the catalogue answer becomes empty for it. Readers that list what can be sold look at
`sold`, as for the other values in 024. `CatalogueItem::on_sale` leaves out what has no price, so a Not sold product is
not in it. A second query, `CatalogueItem::supplies`, gives those: the answers for the app and the Counter add them,
because the warning needs their units. Setting it to be sold again needs a price in the same save.

**A sale that has it**: attended `409 price_changed`; a waited one is stored if the product was sold at an earlier time,
and else held with `unknown_price`, because there was none.

## R8. Packs

**Decision**: Two columns on `catalogue_items`, `pack_name` and `pack_units`, the same for all variants of an item. The
devices turn packs and units into units and send units. The server stores units only.

**Rationale**: AS6-4: a changed size changes nothing that is stored.

**Alternatives considered**: Sending packs: a tablet that was offline while the size changed would store another amount than
it showed.

## R9. The update of a shop in use

**Decision**: One new migration, `…_create_use_tables.rs`, in the form of 025 R11. It makes `stock_entries` and `item_ways`
again with wider checks, copies and counts all rows, adds the two columns and makes the new tables. No row gets another
value.

## R10. Reports

**Decision**: The page of a product, which has a row for each type of entry today, gets the row Used beside Sold. Both
are what left; `Put back by voids` stays a row of its own for both. Closing is still the sum. Used opens to what each
item used, by `used_by_id`, with what was put back of it. The list of products keeps its columns: it has none for Sold
or Written off either. Attendants have no list of entries today and get none. The value of a count difference is left
out for a product that is Not sold now, also for a count from when it was sold; its units are shown.

Item totals and shift totals read sale lines and stay as they are; a test proves it (AS5-4).

## R11. Lowest app version

As in 024 and 025. An older app would offer a product without a price, and its units on hand would be wrong.
