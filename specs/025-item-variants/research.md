# Research: Variants

Findings from the code on 2026-12-27, then the decisions R1 to R13. 024 is built first; what it adds is taken as there.

## Findings

- Price, stock, low-stock level, places in packages, add-ons, sale lines and totals all hang on `item_id`.
- `catalogue_items.name` is limited to 60 characters and unique in the shop. "Item, value, value, value" can have 126.
- SQLite cannot change a `CHECK`. The table must be made again, which needs foreign key checks off, and those can only be
  turned off outside a transaction. The framework has `without_foreign_key_constraints` for this: it runs one
  transaction and checks every reference before it ends.
- Triggers of other tables that name `catalogue_items` break when it is renamed. They are `package_parts_of_a_package`,
  `package_part_items_no_package` and `stock_entries_product`, and those that 024 adds.
- Every new product gets an opening entry in the stock, also with 0 units.
- `active` is read in many places: Sell, the catalogue answer, packages, stock, the checks of a sale.
- The form of an item is `ItemForm.tsx` (278 lines). Neither Sell nor the Counter has a search.

## R1. A variant is an item of the price list

**Decision**: Each variant is a row of `catalogue_items` with its own price, stock, low-stock level and `active`. New
tables hold what joins them: `item_families` (the item as the owner sees it), `item_options`, `item_option_values` and
`variant_values`. An item without variants has no family and is as today.

**Rationale**: Everything that hangs on `item_id` works for a variant without a change: selling, stock, voids, packages,
add-ons, holding, totals. An item that gets variants keeps its row, so its stock, price, history and places stay by
themselves (FR-008), and so does a sale that a tablet made without knowing (FR-023).

**Alternatives considered**: A table of variants under the item, with a variant id beside every `item_id`: eight tables
and every reader change, and what was sold before has to be moved. One JSON list on the item: no stock entry could name
a variant.

## R2. The name

**Decision**: The row of a variant is named in full: `Linen Spray, 200 ml`, the item and its values in the order of the
options. The action writes it anew when the item, an option's order or a value changes. The limit of the column becomes
130; the limits for the owner stay: 60 for the item, 20 for a value.

**Rationale**: FR-020 asks for this name everywhere, and everywhere already shows `name`.

**Consequence**: `catalogue_items` is made again, once (R11).

**Alternatives considered**: At most 60 in all: "Shoe Cleaning, Premium, Colored" fits, but a longer item name would be
refused because of its values. A second column for the long name: every reader has to know which one to show.

## R3. Shared settings

**Decision**: Kind, unit, icon, colour, photo and name settings, `tracked`, Sold, One only and the add-ons are stored on
every variant and written to all in one save. The form reads them from the first. One test makes families by random
steps and checks that these are equal in all variants.

**Rationale**: Readers find them where they are today.

## R4. Not for some values

**Decision**: Each variant's set of add-ons (024) has all add-ons of the item. A new table `add_on_set_not_for` names the
values for which one is not offered. A variant offers an add-on unless it has such a value.

**Rationale**: A new value offers all add-ons, and a new colour of Premium stays without Water Repellent, without the
owner saying it again. The app needs the reason in words ("Not with Premium"), so the value must be known.

**Alternatives considered**: Leaving it out of the variant's set: which value was meant cannot be told when other
combinations are off.

## R5. On sale, off, retired

**Decision**: A combination that was never on has no row. One that was on and is turned off is `active` 0, which is also
"retired". Retiring the item turns off every variant and marks those that were on (`retired_with_item`); putting it back
turns on the marked ones. The item is on sale when one of its variants is.

**Rationale**: `active` keeps meaning "on sale", so no reader changes.

## R6. Turning on, adding and removing

| Step | What happens to the rows |
|---|---|
| Turn on, item was sold, has a stock, or is in a package or offered as an add-on | the row becomes the variant that the owner names; it cannot be left open |
| Turn on, none of these | the row is dropped (`dropped_ms`): kept, never shown or offered. New rows for the variants |
| Add a value | new rows for the combinations that are on |
| Add an option | each row gets the value that the owner names; new rows for the others |
| Remove an option or a value, or turn off | only while none of the variants was sold or has a stock entry. The first row of each remaining combination stays, the others are dropped |

"In a package or offered" is about the present ones, so that no place is lost (FR-008). 027 adds one more place: a
service that uses it. An opening entry of 0 units does not count as a stock entry here, because every product has one.

**A sale from a tablet that did not know**: its `item_id` is the row. When the row became a variant, the sale is that
variant's. When it was dropped, the sale is held (`unknown_parts`), and the words are "It now comes in variants."

## R7. One save

**Decision**: The form sends the item as it should be: options with values, and the variants that are on with price,
opening units and low-stock level. `actions/item_variants.rs` compares it with what is there and does the steps of R6
in one transaction, with one history entry for the item and one for each variant that changed. Values and options are
known by their ids, so that a rename is not a removal.

**Rationale**: The order of steps matters, and half of a save must never stay.

## R8. What a sale keeps

**Decision**: `sale_lines`, `sale_line_parts` and `sale_add_ons` get one nullable column `variant`: the id and name of the
item and the names of its options and values, as JSON. The full name is in `item_name`. The history entry has `variant`
only when there is one.

**Rationale**: FR-018 asks for the names as they were. They are only read together and shown, never searched, so one
column is enough. Empty means "sold without a variant", which AS6-4 needs.

## R9. Picking

**Decision**: `VariantTiles` in the app and `VariantPick.tsx` on the web, on the tile and the sheet of 024, without
pictures. Which values can be picked, the lowest price of each, and when the pick is complete is one pure function,
in Kotlin (`sale/Variants.kt`) and TypeScript (`lib/variants.ts`), with shared examples `tests/fixtures/variants.json`.

Changing the variant of a line keeps the single items with their photos and add-ons, and names the add-ons that come off.
Two lines of the same variant become one when none of their single items has a photo or an add-on.

## R10. Search

**Decision**: A search field on Sell and the Counter, over the names on the device. Every word that was typed must be at the
start of a word of the name, without regard to capitals. It finds items, and for a value the variants that have it; one
tap adds one. While it is empty, the screen is as today. Items that are not sold alone are not found (024 AS3-2).

**Rationale**: FR-015 and AS2-7 name a search that is not there today.

## R11. The update of a shop in use

**Decision**: One new migration, `…_create_variant_tables.rs`, in the form that gets the connection, because foreign key
checks must be off while `catalogue_items` is made again. Steps, all in one transaction: drop the triggers that name it;
make the new table with the wider name and the new columns; copy all rows; compare the number of rows; drop the old one;
rename; make its triggers and the others again; make the new tables. It can be run again after it was cut off, because
the transaction ends whole or not at all, and it starts by looking whether the new column is there.

On PostgreSQL the constraint is changed in place.

This is the first migration that makes a table again, so it is the first task: tried on the 0.1.0 data of 024, with the
history check before and after, and cut off in the middle. A backup is made by every deployment before it.

## R12. Lists with variants

**Decision**: Prices, Stock and Item totals group rows by family: one row that opens. The server gives rows as today with
`family`, and one function in `resources` groups them. An item's row in Item totals is the sum of its variants and of
what was sold before it had any, which has its own line `Without a variant`.

## R13. Lowest app version

As in 024: the server asks for the version that has variants. An older app would show each variant as an item of its own
and could not say which one was meant.
