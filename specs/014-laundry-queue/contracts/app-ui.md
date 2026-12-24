# App UI Contract: Queue

Adds to [010's app-ui.md](../../010-attendant-android-pos/contracts/app-ui.md),
[013's](../../013-offline-selling/contracts/app-ui.md) and [015's](../../015-payment-methods/contracts/app-ui.md);
their colours, type, spacing and touch sizes hold. Texts say what something means for the attendant's work, never
what the owner sees, checks or decides (FR-028). Built after 013 US7 is merged.

## Tabs

`Sell`, `Queue`, `Shift`, `Stock`. With no shift open the tabs show too: Queue works, the others show the form
that opens a shift. The app opens on Sell with a shift and on Queue without one.

## Sell

- A wash or a dry goes into the sale with one tap. No machine is asked; the machine step is gone.
- The sale sheet, only when it has a wash or a dry:
  - field `Name on the bag (optional)`, 40 characters, with the names of orders in the queue offered while typing;
  - `Pay later` as the last payment choice. The choices show even in a shop with only cash.
- With `Pay later` the button is `Record, not paid`.
- **After the sale**: a full sheet with `Order`, the number as the largest text of the app (at least 96 sp), the
  name, `Not paid ₱140.00` if so, and `Write 27 on the bag.` Buttons `Put in a machine` and `Leave it waiting`.
- A sale without a wash or a dry works as today.
- No numbers left: a wash or a dry cannot be added, with `Connect this tablet to sell washes and dries.`

## Queue

From top to bottom:

| Part | Content |
|---|---|
| Search | `Number or name`; finds orders in the queue and those released in the last 30 days |
| Offline line | `Changes from other tablets may be missing.` |
| Groups | `To wash 3`, `Washing 2`, `To dry 1`, `Drying 2`, `To fold and pack 1`, `Ready 4`; empty ones are left out |
| Empty | `Nothing in the queue.` |

Each group has its own drawn sign and its name in words. Longest waiting first.

**A row**: the number large, the name, the machine or machines, and one line of status:

| Case | Text |
|---|---|
| waiting | `Waiting 25 min` |
| machine runs | `Washer 2, running` |
| finished | `Washer 2, finished 12 min ago` |
| started again | `Taken out of Washer 2, or still in it?` |
| several loads | `1 of 2 washes started` |
| not paid | `Not paid ₱140.00` |
| void | `Void requested`, `Voided` |
| not sent yet | the waiting mark of 013 |

A row is one item for a screen reader: `Order 27, Ana, washing, Washer 2, finished 12 minutes ago, not paid
140 pesos`.

## An order (sheet)

Number, name with `Change`, status, loads, and one main button for the next step:

| Stage | Main button | Also |
|---|---|---|
| To wash | `Put in a washer` | `Not done` |
| Washing | `Put in a dryer`, or `Taken out` without a dry | `Taken out`, `Wrong washer` |
| To dry | `Put in a dryer` | `Not done` |
| Drying | `Packed` | `Taken out`, `Wrong dryer` |
| To fold and pack | `Packed` | |
| Ready | `Released` | |
| any | | `Take payment` if not paid, `Undo last step`, `Release now`, `Request void` when allowed |

With several loads each has its line (`Load 1: Washer 1`, `Load 2: waiting`) and its own button. After a step the
sheet closes and a snackbar says `27 is in Washer 2`, with `Undo`.

One wash and one dry take four steps of at most three taps: row, main button, machine (SC-002).

## Pick a machine (sheet)

The active machines of the kind, free ones first, then by name. Each shows its picture, name, state and the order
in it (`27 Ana`). A running one can be picked. Offline: no states, and `Machine states are not available while
offline.`

**It holds another order**: `28 Ben is in Dryer 1.` Buttons `Ben's clothes were taken out`, `Both are in it`,
`Back`. Without a name: `Order 28's clothes were taken out`.

## Packed with something unmarked

`Which washer was load 2 in?` with the machines, and `It was not washed` with a reason. One question after the
other, then packed. No time is asked.

## Release

| Case | Shown |
|---|---|
| Ready and paid | released at once, snackbar with `Undo` |
| Not ready | `Not done yet: Dry.` and a reason; button `Release anyway` |
| Not paid | **Take payment**, then released, with one button `Take ₱140.00 and release` |
| Not paid, `Back` | nothing changes |
| Already released | `Released today, 14:05, by Ana.` |

`Not released` on a released order asks for a reason and puts the order back where it was. `Undo` in the snackbar
does the same with the reason `Tapped by mistake`.

## Take payment

The payment screen of 015, with the sale's amount. No shift open: `Open a shift to take a payment.` and the
button to open one. For a method, code, reference and photo are as at a sale.

## Problems

| Case | Text |
|---|---|
| Changed on another tablet | `This order was just changed.` and the order as it is now |
| Already paid | `Already paid.` |
| Not recording | the text of 013 for sales |

## Shift and closing

- Under the money: `Paid for earlier orders` with number, amount and method, and `Not paid` with number and
  amount. Both only when there are any.
- A payment with a photo has `Photo`, as a sale has in 015.
- A payment taken in this shift has `Undo payment`, with a reason. After it: `Undo requested`. The money counts
  until it is decided.
- Closing with orders in the queue is not blocked and says nothing about them.
