# Contract: Attendant API

Every change is an optional field. This feature does not raise the lowest app version allowed; the app that has this is the
next one. An older app sends nothing new and is recorded as today (AS5-9). An older server would ignore the new fields but refuse a
reference with a space or hyphen, so the server is always updated before the tablets.

## `GET` payment methods

Each method also has `account`: the account its customers pay to (of the code, or the number the owner typed), or null.
It is in the kept list for offline use.

## Records `sale` and `payment`

`photo` can have `receipt`, and every field in it can be missing:

```json
"photo": {
  "sha256": "…", "amount_minor": 14000,
  "receipt": {
    "reference": "7AD1 40EC B92F", "instapay": "305917",
    "day": "2026-12-27", "time": "10:32",
    "account": "********4471", "account_name": "L*** S.",
    "fee_minor": 1500, "state": "complete"
  }
}
```

- `day` and `time` are as printed, in the shop's time zone.
- A field that breaks its rule is dropped, and the record is stored (FR-020). No refusal comes from `receipt`.
- When the receipt has only an InstaPay number, it is in `reference.number` and in `instapay` (AS5-3).
- The server decides what does not fit; the app does not send its own answer.

`reference.number` can have spaces and hyphens. It has 6 to 32 letters and digits without them, and at most 64
characters.

`reference_used` is now also the answer when only spaces, hyphens or capitals differ. Online and for held records.

## `POST receipt-photos`

A third, optional part `text`: the lines as read, UTF-8, at most 20 KB. It is stored and erased with the photo. A photo
that is known already keeps what it had.

## Not given out

Received, "needs a look", and the text of a photo are in no answer of this API (AS3-5, FR-022).
