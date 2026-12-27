# Contract: Owner's site

No new page. Look of the form, the stock and Item totals: `mockups/`, drawn and accepted first (tasks, Gate). All
controls are shadcn components.

## Routes

| Route | Change |
|---|---|
| `GET /shops/{shop}/prices` | `families[]` with options, values and all variants, on or off |
| `POST /shops/{shop}/prices` | optional `variants`: makes an item with variants |
| `PUT /items/{catalogue_item}/variants` | new: the whole item as it should be; handler `item_variants.rs`, `update`. The id is of any of its variants, or of an item without variants to turn them on |
| `GET /shops/{shop}/counter` | `families[]`, and `family`, `values` and `add_ons[].not_for` of each item, as in the catalogue of the attendant API |
| `GET /shops/{shop}/stock` | rows have `family` (`id`, `name`, `options`: their names) and `values`, the names |
| `GET /shops/{shop}/items` | an item with variants is one row with the sum, its own id as `item_id`, and `variants[]`: a row for each that was sold, and last `Without a variant` |

Body of `variants`: `options[]` with `id` (null when new), `name` and `values[]` (`id`, `name`); `variants[]` with `values`
(places), `on`, `price_minor`, `opening`, `low_stock`; `present[]`: for each new option, the place of the value that the
present ones have. The shared fields are those of an item today; `add_ons[]` has ids. `not_for[]` has `add_on` (id), `option` and `value`
(places). All places are from 1. Every field may be left out of the `PUT`, which keeps what is stored.

Only the owner, by the item policy of today.

## The form

- `Variants`: a switch, for products and services. Off: the form of today.
- On: up to three options, each with a name and its values. A value is typed and added with Enter or a comma, dragged or
  moved by buttons, and renamed in place.
- A table of all combinations: name, on or off, price, and for a product units on the shelf and low-stock level. The
  number of variants is above it. `Set price for` all, or all with one value.
- For an item sold before: `Until now it was` with the values to pick from.
- Not saved: the message is beside the field, and the first one gets the focus.
- Below 768 px each row of the table is a block, without scrolling sideways.
- Add-ons: beside each `Not for`, a `DropdownMenu` with the values.

## Prices, Stock, Item totals

| Page | An item with variants |
|---|---|
| Prices | one row with the range of prices and `6 variants`; opens to each with price, on or off, `Retire` and `Put back`. Add-ons with `Not for Premium` |
| Stock | its name with the variants under it, each with units, `Low` and its own entries |
| Item totals | one row with the sum; opens to each variant, and `Without a variant` for what was sold before |

Low-stock notices name the variant.

## Counter

As in the app contract, in a dialog or a sheet (024). Search field above the kinds; `/` puts the focus in it. The
arrow keys move between the values of an option, Tab to the next option.

## Everywhere else

The full name, as sold: sale cards, Queue, held records, voids, change history.

| Change | Words |
|---|---|
| Turned on | `Now comes in Size: 100 ml, 200 ml. Until now it was 100 ml.` |
| Value added, renamed | `Size: added 300 ml`, `Size: 200 ml → 250 ml` |
| Variant off, on | `Red, 10 m: off`, `on` |
| Not offered | `Water Repellent: not for Premium` |
