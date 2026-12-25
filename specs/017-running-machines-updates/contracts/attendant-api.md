# Contract: Attendant API, `/api/attendant/v1`

Changes to 014's contract. Lowest app version: 6.

## Kind `queue` in `POST /records`

```json
{ "step": "put_in", "run": { "kind": "washer", "no": 1 }, "machine_id": "…", "running": "stopped", "others": "taken_out" }
```

| Field | Rule |
|---|---|
| `running` | optional, only for `put_in` and `move`: `in_it` or `stopped`; else `422 invalid` |

| Case | Attended | Waited |
|---|---|---|
| the machine runs, no `running` | `409 machine_running` | stored |
| it runs, with `running`, holds another order, no `others` | `409 machine_taken`, as in 014 | stored |
| it does not run, or its state is not known, with `running` | stored with the answer | stored with the answer |

`409 machine_running`: `code`, `message` (`Washer 2 is running.`), the same message under `errors.machine_id`, and
`others`: every other order in it, those sold first at the front, `[]` when there is none. `409 machine_taken` has the
same `others` instead of 014's one order, since the answer is about all of them:

```json
{ "others": [{ "number": 28, "name": "Ben" }, { "number": 29 }] }
```

A step refused so leaves nothing behind; the same record can be sent again with the answers.

Several steps in one save: each `put_in` and `move` is checked by itself. In a save that also has `packed`, the
`put_in`s say where a load was, not where it goes now, so a running machine is not asked about.

## `GET /queue`

| Where | New |
|---|---|
| `orders[].entries[]` | `running`; left out when not said |
| `orders[].machines[]` | one for each run that is in a machine, with its `run`, no longer one for each machine: two washes of an order in one machine can differ |
| `orders[].machines[]` | `old_run_until_ms`; left out when there is none (data-model). Until then the app shows no `Running` for this order |

## After a rebuild

Nothing changes for a tablet: the same address, certificate and token. `X-Wattlark-Through` is never lower than before.

A record that had arrived before the rebuild and is sent again: `stored` with an empty `body`, attended or not, and nothing
is stored. The photo of the receipt of such a sale: `410 not_needed`.

## `GET /machine-states`

Unchanged (010 research R18): `running` is `false` for an idle machine and for one whose plug says nothing. The app does not
tell attendants which plugs cannot be read.
