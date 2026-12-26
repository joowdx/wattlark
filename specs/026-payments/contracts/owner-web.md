# Contract: Owner's website

All addresses are for the owner only (AS1-9). The look is that of [the mock-up](../mockups/web.html).

## Routes

| Method | Address | What |
|---|---|---|
| GET | `/shops/{shop}/payments/taken` | the page |
| PUT | `/payments/taken/{payment}/received` | tick or take away; needs a sound history (`audit_ok`) |
| GET | `/sales/{sale}/photo`, `/payments/{later_payment}/photo` | as today |
| POST | `/payments/{later_payment}/undo` | as today |
| GET | `/methods/{payment_method}/sales` | removed |

`{payment}` is the later payment's id, or the sale's when it was paid at once.

## The page's address

| Parameter | Meaning |
|---|---|
| `from`, `to` | days of the payment; neither given: the last seven days, today included |
| `method` | a method's id, or `cash` |
| `show` | `look`, `open` (not received), or none |
| `number` | search (research R15); days, `method` and `show` are kept in the address and not used (AS4-5) |
| `shift` | one shift |
| `day`, `owner` | what was taken with no shift |
| `of=shifts` with `from`, `to`, `attendant` | the shifts opened on these days, as the figure on Shifts |

A refused date is said beside its field, as on Shifts. A shift or method of another shop is a 404.

## Props of the page

| Prop | Content |
|---|---|
| `payments` | scroll prop: 50 payments at a time, newest first |
| `totals` | `cash`, `methods[] {id, name, total}`, `count`, `open {count, total}`, `look` (count) for the filter |
| `filters` | as picked |
| `methods` | those to choose from: all with a payment, and the active ones |
| `within` | null, or `{attendant, at_closing}` for a shift, a day or a period |

`totals.count` has all payments shown; the sums only those that count. `look` and `open` are counted without `show`.

Shared prop `paymentsToCheck`: how many need a look, of any day, on the tab Payments; none for attendants.

## A payment

The same in `payments` and in `sale.payments`:

```json
{
  "id": "…", "sale_id": "…", "later": true,
  "ts_ms": 0, "arrived_ms": 0, "time_certain": true,
  "name": "Order 17, Nilo", "sold": "1 × Standard Wash",
  "method": {"id": "…", "name": "GCash"}, "account": {"number": "0917 555 0142"},
  "amount": {"minor": 14000, "text": "₱140.00"},
  "reference": "204615", "ref_source": "read", "ref_read": null,
  "photo": "here", "photo_url": "…", "sale_url": "…",
  "receipt": {"amount": {}, "day": "2026-12-26", "time": "23:54", "reference": "1F70 0A3C 5521",
              "instapay": "204615", "account": "0917 555 0142", "account_name": "LI*A S."},
  "doubts": [{"short": "Receipt says ₱400.00", "text": "The receipt says ₱400.00. The payment is ₱140.00."}],
  "state": "counted",
  "old_details": false, "deleted_method": false,
  "by": "Jun", "device": "Counter tablet", "by_owner": false, "taken_by_other": true,
  "undos": [], "can_undo": true,
  "received": {"by": "Liza", "ts_ms": 0}
}
```

- `method` null means cash. `receipt` null means that nothing was kept. `received` is null for attendants and cash.
- `state`: `counted`, `undone`, `voided`, `double`.
- With 024, a payment for several sales of an order is one entry: `amount` is the sum, `name` and `sold` are those of the
  order with its add-ons, and `state` is `voided` only when none of its sales counts (research R3).
- `doubts` has the most important first (research R7). For the same number it also has the other payment's `id` and name.
- `old_details` and `deleted_method` are marks of 015. They stay, and are no reason to look.

## Received

`{"received": true}`. Answer: back to the page; the page asks only for `totals` and `paymentsToCheck`.

| Refusal | When |
|---|---|
| 422 | the payment is cash |
| 404 | no such payment |

## The sale card

Each payment is one line, `Paid by GCash, 1:47 AM · 204615`, with the small photo and the note. It names who took it
only when it was not who sold it. Cash paid at once says only "Cash" (AS7-5) and opens nothing.

A held record is not a payment yet (AS1-7). Its line shows the same facts and its photo as today, and opens nothing.

## Texts

| Where | Text |
|---|---|
| Nothing in these days | No payments here. |
| Search too short | Type at least 4 characters. |
| Search without a result | No payment has this number. One without a reference, or still on a device, cannot be found. |
| End of the list | No older payments in these days. / No other payment has this number. |
| Loading failed | Older payments could not be loaded. **Try again** |
| Tick not saved | This was not saved. Try again. |
| Other total at closing | The total was ₱… at closing. |
