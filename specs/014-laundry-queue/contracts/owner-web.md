# Contract: Owner Web

Follows the look of 011 ([web-ui.md](../../011-owner-web-look/contracts/web-ui.md)) and 016 (`FormOverlay`,
shadcn for every control). Owner only.

## Routes

| Route | Handler | Notes |
|---|---|---|
| `GET /shops/{shop}/queue` | `queues::show` | page `Queue/Index`; `released` is an optional prop, read at the first search |
| `GET /shops/{shop}/released-orders` | `released_orders::index` | page `Queue/Released`; `day?`, `released_by?` |
| `GET /shops/{shop}/unpaid-orders` | `unpaid_orders::index` | page `Queue/Unpaid` |
| `GET /orders/{order}` | `orders::show` | page `Queue/Order`; it offers `Mark a step` only while the queue opens the order |
| `POST /orders/{order}/steps` | `order_steps::store` | `submit_key`, `after`, `steps` as in [attendant-api.md](attendant-api.md) kind `queue` |
| `PUT /orders/{order}/name` | `order_names::update` | `submit_key`, `name` or null |
| `POST /orders/{order}/payments` | `later_payments::store` | `submit_key`, `shift_id` shown, `payment`, `version_id?`, `reference?`, `release` (bool) |
| `GET /payments/{payment}/receipt-photo` | `payment_photos::show` | JPEG, `no-store`, as for a sale in 015 |
| `POST /payments/{payment}/undo` | `payment_undo_requests::store` | `reason`; the owner's own is approved at once |
| `POST /payment-undo-requests/{request}/decision` | `payment_undo_decisions::store` | `outcome`, `note?` |

- All writes are behind the history check. What does not exist or is another shop's is `404`; an attendant is
  refused as on every owner page.
- Refusals are those of the attended column in attendant-api, as field errors. `not_paid` does not refuse the
  owner: a release without payment needs a `reason`, and the order stays owed.
- `POST …/payments` with `release` does both in one save.
- Requests to undo a payment are rows of their own on the page of void requests.

## Navigation

A new section `Queue` between Sales and Status, with `Queue`, `Not paid (3)`, `Released`. Void requests in Sales
count payment undos too.

## Queue (`Queue/Index`)

- The groups, rows, signs and texts of the app ([app-ui.md](app-ui.md)). Groups are columns on a wide window and
  a list on a narrow one.
- Search finds orders in the queue and those released in the last 30 days. It works in the browser, as in the
  app, so a customer's name is never part of an address.
- Every step of the app, in a `FormOverlay`, with or without a shift open. `Not paid` orders have `Take payment`
  and `Release without payment`.
- `To check (2)`, above the groups and only when there are any: orders in the queue or released in the last 30
  days with a step that had no effect, or with two payments.

| Case | Text |
|---|---|
| run put in twice | `Two tablets marked the wash of 27. It counts once, for Washer 2 (Jun, 2:02 PM).` |
| released twice | `27 was released twice. The first counts (Ana, 5:40 PM).` |
| other step | `A step of 27 came too late and had no effect.` |
| two payments | `27 was paid twice. Jun's ₱140.00 of 2:02 PM counts. Undo the wrong one.` |

- A new `queue` event on the live feed reloads the page's data, on `Status` and a machine's page too.

## Not paid (`Queue/Unpaid`)

Oldest first: number, name, amount, age, who sold it, stage, `Released without payment` where it was. On top the
total owed and the number of orders.

## Released (`Queue/Released`)

By day and by who released it. Number, name while it is kept, time, tablet; `Released early` with its reason,
`Not paid`.

## An order (`Queue/Order`)

- Number, name with `Change`, stage, runs with their machines, payment, void state, link to the sale.
- Every step, oldest first: what, who, when, which tablet, `Arrived later`, reason, and `Taken back` or `Had no
  effect` with why.

## Counter

- No machine field. Name, `Pay later` and the order's number after the sale, as in the app.
- `Pay later` is offered only when a line is a wash or a dry.

## Status and a machine's page

- The order in the machine now, by number and name. After it started again: `It started again. The last order in
  it was 27.`
- The machine's page lists the orders that were in it, with from and to. It says nothing about cycles.

## Shifts, days without a shift, periods

- Figures count money taken. Two lists: `Not paid when it closed` and `Paid for earlier orders`, each row a link
  to its order.
- Item totals gain `Not paid yet` beside the total.
- A sale shows its order's number, `Not paid`, or `Paid later` with when, by whom and how.

## The check (`Reconciliation`)

| Place | Added |
|---|---|
| a machine's row | `2 not paid yet` beside the sold count |
| more counted than sold, runs of the kind waiting at the end | `A sold load may have been started without being marked.` |
| the shift, apart from the machines | `Sold and waiting: 2 washes, 1 dry` |
| the shift | runs not done: order, wash or dry, reason, who |
| the machine's timeline | `Put in: 27, Wash`, `Voided` and `Not paid` where they apply, in place of the sale |

Every other verdict and text stays.

## Held records

A held sale shows its order number and name, `Pay later`, and no machine. A held release says `27 is not paid.`;
accepting it releases the order with the owner's reason.
