# Contract: Owner Web Screens for Late Records

Follows the look of 011 ([web-ui.md](../../011-owner-web-look/contracts/web-ui.md)); works in the
current look if this is built before 011 US4. Owner only.

## Routes

| Route | Handler | Notes |
|---|---|---|
| `GET /shops/{shop}/held-records` | `held_records::index` | open ones first, then the last 50 decided |
| `POST /held-records/{phone_record}/decision` | `held_decisions::store` | behind the history check |

`POST` takes `outcome` (`accept`, `refuse`), `reason` (1 to 200 characters), `with_waiting` (also
decide the records that wait for this one) and `anyway` (accept although the reference is already
used or the item never had that price; ignored for the other reasons).

| Case | Answer |
|---|---|
| decided | back to the list with a message |
| already decided | `409`, message naming who and when |
| cannot be stored | field error on `outcome` with the reason; it stays held |
| outside the owner's shops | `404` |

## Shown on every page

`HandleInertiaRequests` shares per shop: `heldRecords` (`waiting`, the number to decide, and `ever`), and
`offlineDevices` (name, `last_seen_ms`, `waiting`). The navigation shows the count next to **Held records**, with words for a screen reader
(`2 held records`). The item is shown only when there is one or was one.

## Held records

One card per record: what it is, the attendant, the tablet, `Made 14:05 · arrived 16:40`, its content
(lines and total, float, counted cash or units), and why:

| Reason | Text |
|---|---|
| `made_after_revoke` | Made after this device was revoked |
| `made_after_disable` | Made after {name} was disabled |
| `unknown_sign_in` | {name} never signed in on this device; `Someone` when the shop has no such attendant |
| `reference_used` | This reference is already on another sale (link); changed by 015 |
| `unknown_price` | {item} never had the price {amount} |
| `shift_already_closed` | This shift is already closed |
| `void_live` | This sale already has a void request |
| `waits_for_held` | Belongs to a held {shift, sale} (link) |
| `not_paid` | {number} is not paid; accepting releases it with the owner's reason ([014](../../014-laundry-queue/contracts/owner-web.md)) |
| `unreadable`, `cannot_store` | The server could not read or store it |

Below: `Not in any total until you decide.`, a reason field, `Accept` and `Refuse`. Decided ones show
who, when and the reason.

## Shift (`/shifts/{shift}`) and shift list

- `Device offline from 14:05 to 16:40 · 9 sales arrived later` for each stretch that crosses the shift.
- Late sales, voids, opening and closing: `Made 14:05 · arrived 16:40`. Uncertain: `Time not certain`.
- Closing figures as stored: the cash sales and each payment method's too, each with `₱ 1,420.00 now.` beside
  it when it changed since (`cash_at_closing`, `methods_at_closing`; methods by
  [015](../../015-payment-methods/contracts/owner-web.md)). When the adjustment is not zero:

  | Line | Example |
  |---|---|
  | Expected at closing | ₱ 1,200.00 |
  | 9 sales arrived after closing | + ₱ 810.00 |
  | 1 void approved after closing | − ₱ 90.00 |
  | Expected now | ₱ 1,920.00 |
  | Difference now | − ₱ 20.00 |

- A group `Made after closing` for sales with a later time, saying that they are not in the expected
  cash.
  In the list, `Made after closing, in the total only: ₱ 20.00 cash, ₱ 15.00 BPI` in the shift's row:
  the total of the page has them, the row's amounts do not.
- `Overlapped with {name}'s shift, 13:00 to 18:00` with a link, on both shifts and in the list.
- `Counter tablet is offline since 14:05. Sales may be missing.` when the shift can still change.

## Other pages

| Page | Change |
|---|---|
| Item sales, day totals, stock report, the check | the same offline line when the period can still change (data-model, "can still change") |
| Stock item | entries in the order made, late ones with both times; a count's variance as worked out now, and `Was −2 when counted` when it differs |
| The check, shift and machine | overlapping shifts shown as one group: `Counted together with {name}'s shift` |
| Devices | `Last online 14:05 · 3 waiting` or `Online`; the last 10 offline stretches; `Record 3 is missing` with when its neighbours were made; records with an uncertain time |
| Counter | uses the shop's open shift (data-model); if two are open it names the one it uses |

A missing number that arrives later goes away by itself.
