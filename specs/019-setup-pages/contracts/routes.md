# Contract: Routes, Props and Messages

Who may use each route stays as it is: the owner, and changes stop while the change history is broken. The API
(`/api/…`) and the attendant app do not change.

## Routes

| Route | Change |
|---|---|
| `GET /shops/{shop}/accounts` | goes: answers 405, because `POST` stays at this address |
| `GET /shops/{shop}/plugs/scan` | goes: not found |
| `GET /shops/{shop}/plugs` | props below |
| `POST /shops/{shop}/scan` | redirects to Plugs and flashes `scan` |
| `POST /shops/{shop}/plugs` | redirects to Plugs with a message; was Status at the plug |
| `POST /shops/{shop}/accounts` | redirects to Plugs; same message |
| `PUT /accounts/{account}/password` | no change: back to the page it came from |
| `POST /plugs/{plug}/enable`, `/disable` | no change |
| `PUT /machines/{machine}/plug` | back to the page it came from, Status or Setup › Machines; was always Machines |
| `GET /shops/{shop}/status` | props below |

Fields and rules of every form are as today.

## `GET /shops/{shop}/plugs` → page `Plugs`

| Prop | Change |
|---|---|
| `devices` | unchanged |
| `accounts`, `machines` | unchanged |
| `drivers` | unchanged |
| `vendors` | new here, as Accounts had it |
| `old` | goes |

## `GET /shops/{shop}/status` → page `Status`

| Prop | Change |
|---|---|
| `machines[].device`, `unassigned[]` | gain `account: { id, login }` |
| `machines[].status.next` | `{ href }`: its `text` goes, here, in the live stream and wherever a status is sent |
| the rest | unchanged; the flag `profile_not_validated` is still sent, and Status does not show it |

`next` is there for the same causes as before. The attendant app does not read it.

## Flash `scan`

Sent once, after a scan that ended. Its fields are in [data-model.md](../data-model.md).

```json
{
  "at_ms": 1798161160000,
  "account_id": "0198…",
  "target": null,
  "found": [
    { "mac": "AA:BB:CC:DD:EE:04", "ip": "192.168.1.24", "model": "P110M", "driver": "tapo.p110m", "registered": false }
  ]
}
```

It never carries a password, a token or an account's name.

## Messages

| When | Text | Where | Today |
|---|---|---|---|
| plug added to a machine | "Plug added to Washer 3." | above the page | new |
| plug added without one | "Plug added." | above the page | new |
| account added | "Account liza@example.com added." | above the page | same |
| password saved | "Password saved." | above the page | same |
| scan already running | "A scan is already running for this shop. Wait for it to finish." | in the form | same |
| scan failed | "The scan failed." | in the form | same |
| password refused | "The plugs refused this account's password. Save the new one, then scan again." | password stage | was on the page |
| not an IPv4 address, not a MAC address | today's text | beside the field | same |
| MAC address taken, by hand | today's text | beside the field | same |
| MAC address taken, a plug found | today's text | at that plug | same |
| plug fitted, from Status or Setup › Machines | "Plug fitted to Dryer 2." | above the page | was "Plug assigned." |
| plug taken off | "Plug taken off." | above the page | same |
| the plug to fit is on another machine | today's text, which names the machine | beside Plug | same |
| any other refusal on a field the form does not show | the server's text | in the form | was not always seen |

A message above the page is behind the pop-up while it is open. So the pop-up says it in its own way
([web-ui.md](web-ui.md)): "Password saved." above the scan form, and after each plug added the new number in the first
line of the plugs found.

## Links

| From | Was | Is |
|---|---|---|
| Banner about a refused password | `/shops/{shop}/accounts#account-{id}` | `/shops/{shop}/plugs#account-{id}` |
| Offline machine, password refused | the same | the same |
| Offline machine, scan for its address | `/shops/{shop}/plugs#scan` | unchanged; now opens the form |
| Status, machine without a plug | `/shops/{shop}/machines` | Fit a plug over Status; `/shops/{shop}/plugs#scan` when no plug is unassigned |
| Status, unassigned plug | nothing | Fit a plug over Status; `/shops/{shop}/machines` when the shop has no machine |
