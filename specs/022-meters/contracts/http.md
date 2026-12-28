# Contract: Routes and the Live Feed

The owner's pages (`src/routes/web.rs`) and the API of 001 (`src/routes/api.rs`) under the same names. The API answers
in JSON. Only the owner may use any of them, and all others get 403, as today.

## Routes

| Today | New | What |
|---|---|---|
| `GET /shops/{shop}/plugs`, API `/devices` | `GET /shops/{shop}/meters` | the page, or the list |
| `POST /shops/{shop}/plugs`, API `/devices` | `POST /shops/{shop}/meters` | add a meter |
| `POST /shops/{shop}/scan` with an account | `POST /shops/{shop}/scan` without one | look on the network, or at one address |
| `POST /plugs/{plug}/enable`, `/disable`, API `/devices/…` | `POST /meters/{meter}/enable`, `/disable` | |
| none | `PUT /meters/{meter}/password` | the meter's own password |
| none | `PUT /meters/{meter}/channels` | the machine of each channel |
| `PUT /machines/{machine}/plug`, API `/device` | `PUT /machines/{machine}/channel` | fit, move or take off |
| `PUT /accounts/{account}/password` | the same | now tried first |
| `POST /shops/{shop}/accounts` | gone | an account is made with its first meter |
| `GET /shops/{shop}/accounts` (API) | the same | |

In the API the query `device_id` of `/events` becomes `meter_id`, and that of `/readings` becomes `channel_id`.

## `POST /shops/{shop}/scan`

Body: `{ "ip": "192.168.1.50" }`, or empty for the whole network. One scan at a time for a shop (409 `scan_running`).
An address must be IPv4 of a private network (422).

The whole network is: what answers a broadcast, the server's own networks, those with a router that answers, and those
the owner added (FR-030).

`GET /shops/{shop}/scan` (web) tells how far it is: `{ "network": "172.27.50.x", "done": 1, "of": 3 }`, or `null` when no
scan runs. `network` is `null` before the first and after the last.

`PUT /shops/{shop}/networks` (web) saves the whole list of the owner's: `{ "networks": ["10.20.5"] }`. At most 20, each a
private network; a mistake is on `networks`.

A found meter:

```json
{
  "mac": "AA:BB:CC:DD:EE:FF", "ip": "192.168.1.50",
  "driver": "shelly", "maker": "Shelly", "model": "Plus 1PM", "kind": "wired",
  "name": "Dryer 2 meter",
  "support": "supported", "tried": true,
  "sign_in": "password", "channels": 1,
  "registered": null
}
```

| Field | Values |
|---|---|
| `driver` | sent back only; never shown |
| `support` | `supported`, `not_yet`, or `unknown` when the model shows only after signing in |
| `sign_in` | `account`, `password` or `none`. `none` also for a Shelly that has no password set |
| `channels` | empty when the model is not known yet |
| `registered` | empty, or `{ "meter_id", "machines": [names] }`, or `{ "other_shop": true }` |

For an address: 422 on `ip` with `nothing_there` or `not_a_meter`. A meter that is not supported is listed with
`not_yet`.

## `POST /shops/{shop}/meters`

```json
{
  "mac": "…", "ip": "…",
  "account_id": "…", "username": "…", "password": "…",
  "machine_id": "…", "move": false
}
```

Only `mac` and `ip` are always there. `account_id` or `username` with `password` for a meter with an account, `password`
alone for one with its own. `account_id` with `password` when the saved password of that account was refused: the new
one is tried on this meter, and saved for the account with it. `machine_id` only counts for one channel. Refusals are in
data-model "Rules on save".

The answer has the meter with its channels and the power of each, as read a moment ago. It never has a password.

## `PUT /meters/{meter}/channels`

`{ "channels": [{ "id": "…", "machine_id": "…" }], "move": false }`. Channels that are not named stay as they are, and
an empty `machine_id` takes the machine off. All or nothing.

## `PUT /meters/{meter}/password`, `PUT /accounts/{account}/password`

`{ "password": "…" }`. Tried on the first meter that answers. 422 `password_refused` or `locked` on `password`, the
last with the minutes to wait, and nothing is saved. When none answers, or the meter has no password set, it is
saved with `"tried": false`. For a meter
that signs in with an account, or needs nothing, the first is 422.

## Live feed

`GET /shops/{shop}/live`. `state`, `reading` and `cycle` carry `meter_id` and `channel_id` instead of `device_id`, one
message for each channel, also when the whole meter changes. `relay_on` may be `null`. The site keeps its store by
`channel_id`.

## Links

| Link | Opens |
|---|---|
| `/shops/{shop}/meters#add` | Add meter, scanning (was `#scan`) |
| `/shops/{shop}/meters#meter-{id}` | that meter's details |
| `/shops/{shop}/meters#password-{id}` | the same, with New password open and the focus in the field |
