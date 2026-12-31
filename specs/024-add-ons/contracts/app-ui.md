# Contract: App screens

Look: [mockups/app.html](../mockups/app.html). Words are in `strings.xml` and `orders.xml`. What is not drawn there is
drawn first and accepted by the owner (tasks, Gate).

## Tiles

`PickTile`: picture about 110 dp square, name, then units on hand for a product and the price for an add-on. The whole tile
is the button, at least 48 dp high. The grid has at least 3 columns, and 2 at a font size of 150 % and more.

| State | Look | Read out |
|---|---|---|
| Free | – | name, price, units |
| Picked | ring in the accent colour and a tick; the number when it can be more than one | "Picked", "2 taken" |
| Cannot be picked | dimmed, with the reason in place of the units | name, then the reason |

Reasons: `None on hand`; for an extra sale `Has it already`; at the limit of a sale `200 add-ons is the most`.

## The line of a sale (Sell)

- The picture is level with the name. All that is under a line has an indent of 40 dp.
- A package shows a button for each choice: name of the choice, small picture, name of the pick. A pick that is gone:
  `Choose detergent` in the warning colour, and Record sale is off.
- An item that offers add-ons has a row for each single item, numbered when there are several, with a button
  `Add-ons`. Taken ones are under it: small picture, name with `2 ×` before it when more than one, amount.
- More than 30 single items: the rows go on by `Show more`, as today.
- Removing a single item takes its add-ons and photos; Undo brings back both.

## Choice

A sheet with the name of the choice as its title. A tap picks and closes. When the pick changes to one that asks for no
photo and photos were taken: `The photo of … will be erased.` with `Go on` and `Keep`.

## Add-ons

A sheet: title `Add-ons`, the item's name; for several of the line a row `All 10`, `1`, `2` …, opened at the one that
was tapped. The tiles scroll. The foot stays: what they cost together, and `Done`.

| Tap on a tile | One single item | All |
|---|---|---|
| none has it | takes one | each gets one |
| some have it | – | the others get one; the tile says `1 of 3` |
| all have it | One only: off. Others: `+` and `−` in the picture | off for all |
| not enough on hand for all | – | none is given; `Only 2 on hand` |

`+` and `−` go from 0 to 99, or to what is on hand. A sale has at most 200 rows of add-ons, one for each single item and
add-on: a tile that would go over it cannot be picked, and All gives none.

When the last add-on that asked for a photo is taken off and photos were taken: the question of "Choice", with `Go on`
and `Keep`. `Keep` leaves the add-on.

## When the sale was changed elsewhere

The message of `409 price_changed` is shown as today. An add-on that is not offered any more is taken off; one with a new
price gets it; One only leaves one. The total changes in sight, and Record sale is pressed again.

## Queue

- A row of the list names the add-ons after what was bought: `Sole Unyellowing, Water Repellent`. When they do not fit:
  `and 2 more`.
- An order that is open: each add-on under its single item, with picture, name and number, no amount.
- `Add-ons` on each single item that offers some, when the order is not released and a shift is open. The sheet shows
  what it has already as picked, with `Has it already`; then `Go on` shows only the new ones with what they cost, and the
  payment as in a sale: Cash, the methods, Pay later.
- Afterwards the order is shown again. `Owed` is for all its sales, and `Take payment` pays all.
- Order released or voided meanwhile: a message says so, and the order is shown as it is.

## Shift tab

The sheet of a sale: add-ons under their single item with number, price of one and amount. An extra sale has the title
`Added to order 33` and a button to the order. A first sale lists its extra sales. Asking for a void of a first sale names
them: `This also voids what was added later: ₱150.00.`
