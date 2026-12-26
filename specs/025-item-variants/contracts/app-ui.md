# Contract: App screens

Look: [mockups/app.html of 024](../../024-add-ons/mockups/app.html). What is not drawn there (stock, search) is drawn
first and accepted by the owner (tasks, Gate). Tiles, sheets and indents are those of 024.

## Sell

- An item with variants is one card, with `₱120.00 to ₱200.00`, or one price when all are the same.
- A search field above the kinds. Typing shows what is found as rows with full name, price and units; a tap adds one.
  Nothing found: `Nothing found for “300 ml”.`

## Picking a variant

A sheet with the item's name as its title. Each option has its name, and one large tile for each value.

| Options | A tile shows | A tap |
|---|---|---|
| one | value, price, units on hand of a product | adds one and closes |
| two or three | value and `from ₱299.00`; when the others are picked, price and units | picks; the last missing one adds one and closes |

- Nothing is picked at first. A tap on another value of an option changes the pick.
- Not available: dimmed, with `Not with Deep`, `Not sold now` or `None on hand`.
- Closing without a full pick adds nothing.

## The line

- Name of the item, and under it its values as one button: `Premium, White`. A tap opens the sheet with the present pick.
- Changing keeps the number, photos and add-ons. When some add-ons come off:
  `Water Repellent is not offered with Premium and comes off.` with `Go on` and `Keep`.
- Changed to a variant that has a line already: they become one, unless a single item has a photo or an add-on.
- `+` and `−` change that variant without asking.

## Add-ons

One that is not offered for the variant is last, dimmed, with `Not with Premium`.

## Stock

Variants are together under the item's name, each with its values, units and `Low`. Receiving, counting and writing off
are for one variant, as for an item today.

## Queue, Shift

The full name everywhere: `Shoe Cleaning, Deep, White`. Long names go on to a second line and are never cut off.
