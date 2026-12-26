# Contract: Owner's site

Looks: [web.html](../mockups/web.html) for the Counter, [prices.html](../mockups/prices.html) for Prices. All
controls are shadcn components of the site.

## Routes

No new page. Changed:

| Route | Change |
|---|---|
| `POST /shops/{shop}/prices`, `PATCH /items/{catalogue_item}` | `sold`, `one_only`, `add_ons: [id]` (in order) |
| `GET /shops/{shop}/prices` | each item has `sold`, `one_only`, `add_ons`, `offered_by` (names) and `picked_in` (names) |
| `GET /shops/{shop}/counter` | each item has `sold`, `one_only`, `add_ons`, as in the catalogue of the attendant API |
| `POST /shops/{shop}/sales` (Counter) | `lines.*.add_ons`, as in the attendant API |
| `POST /orders/{order}/additions` | new: `submit_key`, `payment`, `add_ons`; handler `order_additions.rs`, `store` |
| `POST /orders/{order}/payments` | pays all that is owed; `amount_minor` as shown |

Only the owner, by the item and shop policies of today.

## Prices

- The table shows the add-ons under the name of an item, as the parts of a package are shown.
- An item not sold on its own has a badge `Add-on only` or `Choice only`. When nothing on sale offers it: `Cannot be sold
  yet`.
- The form has `Sold` (three toggles; products and services), `One only` (switch, with "A single item can have it once";
  not with Choice only) and `Add-ons` (washing, drying, services and packages): a list with picture, name and price, a
  button to remove each, and `Add` that opens a `Command` list of what can be picked.
- Retiring an item that others offer: the dialog names them. `Deep Cleaning and Premium Cleaning will no longer offer it.`

| Refusal | Message |
|---|---|
| Add-on only, but a pick | `It is a pick in Full and Shoe Care. Take it out of them first.` |
| Choice only, but offered | `Deep Cleaning offers it as an add-on. Take it off there first.` |
| a pick that is Add-on only | `Rush Service is Add-on only. Change that first, or pick another.` |

- The package form: a choice holds products and services.

## Counter

As in the app contract: buttons for choices, rows for single items, tiles, All and the numbers. The tiles are in a
dialog from 768 px and in a sheet from the bottom below that. Indent under a line: 20 px. With the keyboard: arrows move
between tiles, Space takes, `+` and `−` change the number, Escape closes and keeps what was taken. The limit of 200 and
the question before photos are erased are as in the app.

## Queue, Released, Unpaid

As in the app contract, with `Add-ons` on each single item for the owner. `Owed` and `Take payment` are for all sales of
the order. "To look at" also lists an extra sale with its reason:

| Reason | Words |
|---|---|
| `released` | `Added after order 33 was released.` |
| `voided` | `Added after order 33 was voided.` |
| `repeated` | `Sole Unyellowing was added twice to Deep Cleaning 2.` |

## Every list of what was sold

`SaleList`, `SoldParts` and the held records show add-ons under their single item, with number, price and amount. A sale
card names its order and its other sales. The dialog of a void of a first sale names the extra sales and what they cost.

## Item totals

An add-on is on its own row in both views, with `6 as an add-on` when some were. The shares of a package are without its
add-ons.

## Change history

| Change | Words |
|---|---|
| Sold | `Sold: On its own → Add-on only` |
| One only | `One only: off → on` |
| Add-ons | `Add-ons: added Rush Service; removed Laces` |
| Extra sale | `Added to order 33: Sole Unyellowing with Deep Cleaning 2, ₱150.00` |
