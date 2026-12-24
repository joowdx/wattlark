# Contract: Attendant API, `/api/attendant/v1`

Changes to [010's API](../../010-attendant-android-pos/contracts/attendant-api.md) and [013's
records](../../013-offline-selling/contracts/device-records.md). Everything not named here stays. Not deployed, so
v1 is changed in place. The app became version 3 with this. The number (2026-12-25) makes it version 4, and version
4 the lowest accepted: an older app would show no number, and the customer could not pay. 014 makes
it version 5.

## `GET /payment-methods` → `200`

Signed-in attendant; does not count as use, like `/machine-states`. Only methods that are on, by name. Cash is
not in it.

```json
{
  "revision": 7,
  "methods": [
    {
      "id": "…", "version_id": "…", "name": "BPI", "asks_reference": true,
      "code": {
        "content": "000201010211…6304A1B2", "kind": "personal",
        "account_name": "JUAN D.", "full_name": "Juan Dela Cruz",
        "takes_amount": true
      }
    },
    { "id": "…", "version_id": "…", "name": "Maya", "asks_reference": true, "number": "0917 555 0123" }
  ]
}
```

`kind` is `personal` or `business`. `takes_amount` is false for a code that was not tried. `account_name` or
`full_name` may be missing, never both. A method has either `code` or `number`; `number` is shown exactly as sent.

## `POST /contact`

The answer gains `methods_revision`, the shop's current revision. It also rises when a method is deleted. When it
differs from the kept list's, the app asks for the list.

## `POST /records`, kind `sale`

`payment` and `gcash_ref` are replaced:

```json
{
  "shift": { "id": "…" }, "lines": [ ],
  "payment": "method",
  "version_id": "…",
  "reference": { "number": "0012345678901", "source": "corrected", "read": "0012345678907" },
  "photo": { "sha256": "…", "amount_minor": 14000 }
}
```

> **Changed by 014**: `payment` may also be `later`. The money then comes with a record of kind `payment`, which has
> the same `version_id`, `reference` and `photo`; `POST /receipt-photos` takes its key too:
> [014's API](../../014-laundry-queue/contracts/attendant-api.md).

| Field | Rule |
|---|---|
| `payment` | `cash` or `method` |
| `version_id` | required for `method`, forbidden for `cash`; any version of a method of this shop |
| `reference` | required when that version asks for one; forbidden for `cash` |
| `reference.source` | `typed`, `read`, `corrected`; the last two only with a photo |
| `reference.read` | required for `corrected`, else forbidden; 1 to 64 characters |
| `photo` | optional, only when that version asks for a reference; `amount_minor` optional |

| Case | Attended | Waited |
|---|---|---|
| the number is on a live sale | `409 reference_used`, naming that sale | held, `reference_used` |
| the method changed, is off or was deleted | stored | stored |
| the version is not the shop's | `422` | held, `cannot_store` |

## `POST /receipt-photos`

The tablet's token only; works with nobody signed in. Multipart: `key` (the sale's record key) and `photo`
(JPEG, at most 1 MB). Not behind the history check.

| Answer | When | The tablet |
|---|---|---|
| `201` | stored | erases its copy |
| `200` | already there | erases its copy |
| `404 sale_unknown` | no such sale from this tablet yet, for example while its record is held | keeps it, tries later |
| `409 photo_differs` | the hash is not the sale's | erases its copy |
| `410 not_needed` | the record was refused, the sale has no photo, or it is over 90 days old | erases its copy |

## `GET /sales/{sale}/receipt-photo` → `200 image/jpeg`

The attendant who recorded the sale, while its shift is open. Everything else is `404`: other attendants, a
closed shift, no photo, erased, not arrived. Sent with `Cache-Control: no-store`.

## Changed shapes

| Shape | Change |
|---|---|
| Sale | `gcash_ref` goes. New: `method` `{ id, name }`, `reference`, `ref_source`, `photo` (`none`, `waiting`, `here`, `missing`, `erased`) |
| Shift, closing summary | `gcash_minor` goes. New: `methods`: `[{ id, name, total_minor }]`, only those used |
