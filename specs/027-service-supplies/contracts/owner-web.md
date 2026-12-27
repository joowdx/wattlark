# Contract: Owner's site

No new page. Look: `mockups/`, drawn first and accepted by the owner (tasks, Gate). All controls are shadcn components.

## Routes

| Route | Change |
|---|---|
| `GET /shops/{shop}/prices` | items have `uses`, `used_by`, `left_out`, `pack`, `sold` with `not_sold` |
| `POST /shops/{shop}/prices`, `PATCH /items/{catalogue_item}`, `PUT /items/{catalogue_item}/variants` | optional `uses[]` (`item_id`, `amount`, or `amounts` by variant), `left_out[]` (`part`, `item_id`), `pack` (`name`, `units`) |
| `GET /shops/{shop}/counter` | items have `uses`, `left_out`; also the Not sold products, with units and an empty price, only for the warning |
| `GET /shops/{shop}/stock` | `sold`, `pack`; units may be below zero |
| `GET /items/{catalogue_item}/stock` | `used`, and by service; `pack` |
| stock entries: stock-in, count, write-off | units only, up to 10,000,000 |

## The form

| Item | Has |
|---|---|
| wash, dry, service | `Uses`: a list to search and add products, each with an amount, its unit and a button to remove it. With variants: `Same for all`, or one amount for each |
| product | `Sold` also has `Not sold`, which hides the price; `Comes in`: name and units; `Used by`: the services with their amounts |
| package | `Uses`: for each part and pick what it uses, with a checkbox, ticked |

- Before saving, in the form: `Full also has a detergent. Leave Ariel out there?` with the button `Save and open Full`,
  which saves this item and then opens the form of that package; when the save is refused, this form stays open. And for
  a retired product `Wash and Hot wash use it. They will use it no more.`

## Prices

What an item uses is under its name: `Uses 1 sachet Ariel`. Under a package is what it leaves out: `Leaves out Ariel of
Wash`. Products that are Not sold are together at the end under
`Not sold`, each with `Used by 3 services` or `Nothing uses it yet`.

## Stock

- On the page of a product, the line under `Summary`, after the dates and the unit, says what it comes in:
  `Comes in: jug of 4,000 ml`. Without a pack it is not there.
- On the page of a product a row `Used` after `Sold`. It opens to each service with its units and, when a void put some
  back, `3 put back`; each leads to the entries and from there to the sale (SC-004). The list of products keeps its
  columns.
- Below zero is marked, with `Below zero`.
- A count difference of a product that is Not sold: units, and `–` for the value.
- Packs in the forms of stock-in, count and write-off, as in the app.

## A sale

Its card has `Used`, closed at first: `1 sachet Ariel, by Wash`. In a voided sale: `Put back`.

## Counter

The warning of the app contract, above the total. What can still be added depends only on what is sold.

## Change history

`Uses: Shoe Cleaner 20 ml → 30 ml`, `Uses: added Ariel, 1 sachet`, `Full: leaves out Ariel of Wash`, `Sold: Not sold`,
`Comes in: jug of 4,000 ml`.

## Shapes

An item is one row for each variant, as in 025. A price that is not there is `null`.

| Where | Shape |
|---|---|
| Prices, item | `uses: [{ item_id, name, unit, amount }]` in the owner's order; `used_by: [{ item_id, name, amount, family }]`, one for each variant, with `family: { id, name } \| null` of the item that it is a variant of; `left_out: [{ part, item_id }]`; `pack: { name, units } \| null`; `sold` with `not_sold`; `price: Money \| null`. All of them on every row, empty where they do not apply |
| Counter, item | `uses: [{ item_id, amount }]`; `left_out: [{ part, item_id }]`; `sold` with `not_sold`, and then `price: null` |
| Sent, an item without variants | `uses: [{ item_id, amount }]`; `left_out: [{ part, item_id }]`; `pack: { name, units } \| null`. A missing key keeps what is stored. An amount or a pack size that cannot be read is sent as a number out of range, such as -1 |
| Sent, an item with variants | `uses: [{ item_id, amount }]` for the same amount, or `[{ item_id, amounts: [20, 30, 0] }]`: one for each entry of `variants.variants`, in that order; null or 0 is nothing. `pack` is the same for all |
| Errors | `uses.0.item_id`, `uses.0.amount`, `uses.0.amounts`, `uses.0.amounts.2`, `pack`, `sold`, `price` |
| Stock list, item | `sold`, `pack` |
| Stock of one product | prop `item` with `sold`, `pack`; `report.by_type.used` (below 0 or 0, as `sold`); prop `used: [{ item_id, name, kind, icon, colour, units, put_back }]`, units above 0; entries with `used_by_id`, `used_by_name`, `sale_id`, and beside `entry` on the row, like `package` and `with`, `sale_url`, the page that has the sale, as on Payments (026). A `voided_back` of something used carries the `used_by_id` and `used_by_name` of the entry it puts back (found by `puts_back_id`; the table keeps them only on `used`) |
| Count differences | `missing_value` is null for a product that is Not sold |
| Sale of the owner | `used: [{ product_id, name, icon, colour, unit, units, by }]`, `by` the name of the item as sold; empty when nothing was used |
