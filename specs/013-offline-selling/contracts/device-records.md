# Contract: Records and Contact, `/api/attendant/v1`

Changes to [010's API](../../010-attendant-android-pos/contracts/attendant-api.md). Everything not
named here stays. Not deployed, so v1 is changed in place and the lowest accepted app version is raised.

Every answer also has these headers:

| Header | Meaning |
|---|---|
| `X-Wattlark-Now` | the server's time in milliseconds (research R10) |
| `X-Wattlark-Through` | on `/me`, `/catalogue`, `/shifts/current`, `/stock`, `/queue`, `/released-orders` and `/order-numbers` (014): the highest number stored from this tablet |

## Removed

| Address | Now |
|---|---|
| `POST /shifts`, `POST /shifts/current/closing`, `POST /sales`, `POST /sales/{sale}/void-requests`, `POST /stock-entries` | a record in `POST /records` |
| code `idle` | sessions no longer end by time |

## With the tablet's token (`X-Wattlark-Phone`)

These work with nobody signed in. A **revoked** tablet is recognised on both; an unknown one gets `401
not_enrolled`. Neither counts as use by the attendant.

### `POST /contact` → `200`

Asked every 3 seconds while the app is on screen, and by the background job.

```json
{ "waiting": 3, "on_screen": true, "sign_in_id": "…" }
```

`sign_in_id` is of the signed-in attendant, or null.

```json
{ "through": 44, "revoked": false, "sign_in": "live", "session": "live", "recording": true,
  "methods_revision": 7 }
```

| Field | Values |
|---|---|
| `sign_in`, `session` | `live`, `none`, `signed_out`, `shift_closed`, `replaced`, `disabled`, `password_reset`, `revoked` |
| `recording` | false while the history check fails; the app keeps its records and says so |
| `methods_revision` | of the shop's payment methods; when it differs, the app asks for their list ([015](../../015-payment-methods/contracts/attendant-api.md)) |
| `queue_revision`, `released_revision` | of the queue and of the released orders, likewise (014) |

`sign_in` is `signed_out` for a sign-in that a newer one renewed. `session` is about the bearer token,
when one is sent. The call writes `last_seen_ms`,
`contact_due_ms` and `waiting`, and a `phone_stretches` row after a missed contact.

### `POST /records` → `200`

```json
{
  "attended": false,
  "records": [
    { "seq": 45, "key": "…", "kind": "sale", "sign_in_id": "…", "attendant": "…",
      "made_ms": 1798077600000, "time_certain": true, "data": { } }
  ]
}
```

- 1 to 50 records in rising `seq`. Each is processed in its own transaction, in order.
- `attendant` is the user's id. It must be the user of `sign_in_id`, else the record is held as
  `unknown_sign_in`, also when the shop has no such attendant.
- `attended: true`: exactly one record, and `Authorization: Bearer` of a live session of the same
  sign-in. `made_ms` is ignored; the server's clock is used.

| `kind` | `data` |
|---|---|
| `shift_open` | `opening_float_minor` |
| `shift_close` | `shift`, `counted_minor` |
| `sale` | `shift`, `lines` as in 010, each line with `shown_minor`; `payment`, `version_id`, `reference`, `photo` as in [015](../../015-payment-methods/contracts/attendant-api.md) |
| `void_request` | `sale`, `reason` |
| `stock` | `type`, `lines` as in 010 |

> **Changed by 014**: new kinds `queue`, `payment` and `payment_undo`; a `sale` may be `later` and carries its
> order's number and no machine; and a customer's name travels beside `data`, in `name`, and is taken off before the
> record is kept: [014's API](../../014-laundry-queue/contracts/attendant-api.md).

`shift` and `sale` are `{ "id": "…" }` for one that the server has confirmed, or `{ "key": "…" }` for
one made by an earlier record.

**Answer**: one result per record processed, in order.

```json
{ "results": [ { "seq": 45, "key": "…", "result": "stored", "body": { } } ], "through": 45 }
```

| `result` | Meaning | The app |
|---|---|---|
| `stored` | on the server; `body` is the shape 010 returned for that kind | removes the record |
| `held` | on the server, waiting for the owner; `body.reason` | removes the record |
| `refused` | only for `attended`; stores nothing; `body` is the 010 error (`code`, `message`, …) | gives it back to the screen, frees the number |

A key that this tablet sent before gets its first result again and changes nothing. For `attended`, the
known key wins over any check.

**Errors for the whole request**: nothing after the last returned result was stored. The app keeps
everything and tries again after 1, 2, 4, up to 30 seconds.

| Status | code | When |
|---|---|---|
| 401 | `not_enrolled`; for `attended` also the session codes | nothing processed |
| 422 | `invalid` | the envelope itself is wrong: more than 50 records, falling numbers, no key |
| 426 | `app_outdated` | records are kept until the app is updated |
| 503 | `audit_broken` | the server is not recording |

If the server fails at the third of five records, it returns `200` with two results. If it fails at the
first, it returns `500`.

A record whose `data` cannot be read, or whose `kind` is unknown, is **held** as `unreadable` when it is
waiting, and `422` when it is attended.

## Sessions

### `POST /sessions` (password, online)

The answer gains `sign_in_id` and `sign_in_key`. Any other live session on this tablet ends as
`replaced`; the attendant's shift stays open.

### `POST /sessions/resumed` (tablet's token) → `201`

```json
{ "sign_in_id": "…", "sign_in_key": "…" }
```

Exchanges the key opened by the password offline for a session, in the shape of `POST /sessions`.

| Status | code | When |
|---|---|---|
| 401 | `password_reset`, `disabled`, `revoked`, `signed_out` | the sign-in has ended; `signed_out` when it was renewed |
| 401 | `bad_credentials` | the key is not that of a sign-in on this tablet |
| 429 | `throttled` | as for `POST /sessions` |

Resuming, like sending, is by the machine: it writes no new sign-in, only a session row.

## Read answers

- `Sale`: gains `key`, `arrived_ms`, `late`, `time_certain`.
- `Shift`: gains `key`; `opened_ms` and `closed_ms` are the times made.
- `POST /enrolments` and `GET /me`: gain `idle_limit_ms`, now the limit for locking.
- `/stock` and the units in `/catalogue`: worked out as in research R14.
