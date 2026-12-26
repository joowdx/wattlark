# App UI Contract: Packages, a Sale's Sheet and the Queue

Changes to 010, 013 and 014. Drawn in [app.html](../mockups/app.html). Words are fixed here; looks are the theme's.

## Sell

- The cards of washing and drying, then heading `Packages` and its cards, then services and products. Chips in the same
  order: `Packages` after `Dry`. Heading and chip are missing when the shop has no package.
- Card: name, price, contents in at most two lines (`Wash, Dry, Ariel, Downy`), picture, count in the sale. Two in a
  row; one from 150 % font size. The name and the price are never cut.
- Contents name the usual product. A quantity above 1 comes first: `2 × Wash`.
- TalkBack: `Full, package, ₱ 180.00, Wash, Dry, Ariel, Downy, 1 in the sale`.
- A tap adds one with the usual products.

## The sale before it is recorded

A package's line has its picture, name, amount and stepper, as any line, and under them its contents:

- fixed parts as text: `Wash, Dry`;
- each choice as a chip with the picked product and an arrow. TalkBack: `Detergent: Ariel, change`. 48 dp high.

There is no control for a fixed part or the price (AS2-3). For a line of two packages, contents say what is in one.

> [024](../../024-add-ons/spec.md) (User Story 7) replaces the chip and the sheet below with a picture button and tiles.
> Until it is built, this is how it works.

**The pick**: a sheet with the choice's name and `In Full`. One row for each product: picture, name, units on hand as
on Sell, a check on the picked one. A tap picks and closes. One without enough left is dimmed and cannot be picked: `None on hand`. No prices.

**Same package, same picks**: the two lines become one.

**A wash or a dry in a package** counts as one sold alone (AS2-6): the sale needs an order number, a name can be put
on it, and `Pay later` is offered.

**Something changed** (AS2-10): the message at the top of the sale is today's for prices, and under each changed line:

| Change | Text |
|---|---|
| price | `Now ₱ 190.00, was ₱ 180.00` |
| parts | `Now with Folding`, `No longer with Dry`, `Now 2 × Wash` |
| a pick that is gone | the chip `Choose detergent`, in the warning colour; `Confirm` is off until one is picked |

On the payment screen, which hides the lines, the same texts stand under its message, each with the package's name
before it. With a pick that is gone, its button is off and the message says to go back and choose.

`Confirm` then sends the new price and parts.

## Shift

Tapping a row opens the sheet; the menu button is where it was. TalkBack: the row is a button, `Show what was sold`.

**The order in a row**: a sale with an order has a line of its own for it, `Order 28 · Ana`, under what was sold; a row
under `Not paid` or `Paid for earlier orders` starts with it. The name is from the same place as the sheet's, so it is
there without a connection; `Order 28` when the tablet has no name. TalkBack reads `Order 28, Ana`.

**The sheet**, title `Sale`:

1. Time and state: `Today, 2:41 PM`, with `Waiting to send`, `Void requested`, `Voided` or `Void rejected`;
   `about` before the time as in the row when it is not certain, and the state of an undo of the payment, as in the
   row.
2. One row for each line: picture, name, `2 × ₱ 12.00`, amount at the end. Under a package a smaller row for each
   thing in it, its name under the package's: picture, name, `2 × ~~₱ 15.00~~ ₱ 13.50`, and its share of the
   package's amount in grey and not bold. The quantity is of all the packages of the line. The struck price is what
   it costs alone, left out when it is not higher. TalkBack: `2 × ₱ 13.50, ₱ 15.00 on its own`. A sale kept from
   before the tablet had those prices has `× 2` and no amounts. These rows have 13 and 12 sp text, the only text
   under 14 sp.
3. `Total` and the amount.
4. How it was paid, `Cash` or `GCash · 1234567`, or `Not paid`; `Order 28 · Ana`, the name from the tablet's
   queue and released orders (`container.queue.orders`), left out when neither has the order; `Sold by Rosa (owner)`.
   In the sheet of a payment for an earlier order the method and reference are those of the payment, not of its sale.
   A sale paid in another shift says `Paid later`.

It is only for reading. It scrolls when long. `Not paid` and `Paid for earlier orders` rows open the same one.

Without the lines: `This needs the connection. The sale was made in an earlier shift.`

## Queue

**A row** gets one line under the name: the washes and dries that are not done, as sold: `Hot wash, 2 × Dry`. At most
two lines, then `+3 more`. In a machine: `Hot wash in Washer 1 · running` or `· finished 6 min ago`, only
`Hot wash in Washer 1` when the state is not known, and 014's question `Taken out of Washer 1, or still in it?` stays.

**An order** gets `Bought` above its steps: a row each with picture, name and `× 1`. Under a package a smaller row for
each thing in it, its name under the package's. No amounts; what is owed is where it was.

**Loads**: `Load 1 · Hot wash, Dry`, then where it is. Buttons are read with it:
`Put in a washer, Hot wash, load 1`; without the load's number when there is only one. Questions of `Packed` and
`Not done` name the wash or dry too.

**Which one**: only after a sale, from `Put in a machine`, and only if the waiting washes have different names.
Title `Which one goes in a washer?`, a row for each name, `2 × Wash` when there are more. A tap opens the list of
machines. With no wash waiting, the same for dries.

Everything above is the same without the connection, from what the tablet has.
