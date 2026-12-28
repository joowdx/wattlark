# Contract: App screens

Look: `mockups/app.html`, accepted by the owner on 2026-12-27.

## Sale

- The buttons are All and then the kinds in the owner's order; the items under All too. Names as today. A kind without items
  has no button.
- When the order changes while a sale is made, the bag and the chosen button stay.

## Queue: the tabs

- Laundry, then each queue with a service on the price list or an order not released in it, in the owner's order. With no
  such queue there are no tabs, as today.
- A tab has the name and the number of orders not released in it. A long name ends with `…`; the screen reader says it
  whole. Tabs that do not fit are moved sideways, and the chosen one is always in view.
- When the chosen tab is gone after a change, Laundry is chosen.

## Queue: the list of a queue

- One group for each step in use, by its name, then Ready, then Released.
- An order is in the group of each step where it has an item, with its one number. A row names and shows only the items of
  that step, and says `1 of 3` when the order has more of them in this queue. The numbers of the items stay:
  `Shoe Cleaning 2`.
- A tab counts an order once. A group counts the orders in it.
- Its button is `Start` at the first step, the name of the next step after that, and `Done` when the next is Ready. A queue
  without steps of the owner has only `Done`. At Ready it is `Release`.
- With one item in that step, the button moves it. With more it opens `Which one?`.
- `1 of 3 released` when some of its things in this queue are out.
- `Shoes released`, or `Laundry released`, when the order has something in another tab and all of that is out.
- An order whose things in this queue are all out is under Released here, also when it is still in another tab.

## Which one?

- The items of this order in this step, each a row with photo, name and number; add-ons under the name. Rows of at least
  56 dp. A tap on a row moves that item and closes the sheet.
- Below, always in view: `All 3` moves all of them, and `Back`.
- The title says the step it goes to: `Which one goes to Cleaning?`, or `Which one is ready?`.
- The snackbar says `Order 22: Shoe Cleaning 2 is in Cleaning`, or `Order 22: all 3 are in Cleaning`, with `Undo` for all
  that the tap moved.

## The opened order

- A part for Laundry, as today, and one for each queue, by name. The steps of a queue have the number of items that are in
  them, when there is more than one item.
- Each item has its step, since when and by whom, its next step as a button, and before it `Undo` as a small round button
  with an arrow, on the same line. A step has the name it had when it was marked.
- A released single item or load says when and by whom, and has no button.
- `Undo` for the last step of Laundry and of each item, `Not released` for each release that stands.
- Photos can be changed while their item is at the first step.
- `Add` offers only the items that are still in the shop.

## Release

| The order | `Release` |
|---|---|
| all that is left is ready | releases it, one tap |
| only some is ready | opens the list, with what is ready ticked |
| nothing is ready | opens the list, with everything ticked |
| has one thing left | as today, without the list |

`Release some` is beside it whenever more than one thing is left.

The list:

- By part: Laundry with `Load 1`, `Load 2`, and each queue with its single items by name and number, photo and step.
- What is ready is ticked, unless it was opened with `Release some`. So giving shoe 1 while 2 and 3 are in Cleaning needs no
  reason.
- A checkbox for each thing, and one for all of a part. Rows of at least 48 dp; the whole row can be tapped.
- An add-on is named under its item and has no checkbox.
- The button says how much: `Release 1 of 3`, `Release all`. It is off with nothing ticked.
- When something ticked is not ready: `Not ready: Shoe Cleaning 2 (Drying)` and the reason, as today.
- When the order is not paid: first the payment of the whole order, as today, then the release of what was ticked.

## Without a connection

- Marks, releases and undoing work with the queues that the app last knew, and are sent later.
- A mark on a step that was removed meanwhile shows the item at the step before it, after the next contact.
- After its update, the app shows and sends what it had kept before (attendant-api "Marks").
