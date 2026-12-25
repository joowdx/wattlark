# Data Model: Setup Pages With One Header, Accounts Inside Plugs, and a Clearer Status

**Nothing stored changes**: no table, column, setting or change-history entry (FR-021). Plug accounts and plugs are
those of 001 and 005. This page describes what is held in memory and in the browser.

## The seven pages (`resources/js/lib/setup.ts`)

| Key | Name | Tint | What it is for |
|---|---|---|---|
| `machines` | Machines | `#14566b` | The washers and dryers in your shop. |
| `plugs` | Plugs | `#6b4f14` | Smart plugs that tell when a machine runs. |
| `items` | Prices | `#4B2A86` | What the counter sells, and for how much. |
| `payment-methods` | Payments | `#14604f` | How customers can pay. |
| `attendants` | Attendants | `#7a2447` | The people who work at your counter. |
| `phones` | Devices | `#38388f` | Where attendants use the Wattlark app. |
| `shop` | Shop | `#853b1e` | The shop's name, time zone and currency. |

The order is the order of the tabs. Each key also has its address and one drawing in `resources/pictures/setup.json`:
`{ light, deep, pieces }`, the two ends of its square's colour and its shapes. Keys are those the tabs use today.

## Latest scan of a shop (server memory, `services/scans.rs`)

| Field | Change |
|---|---|
| `found` | stays: adding a plug takes its model and address from here |
| `at_ms`, `account_id`, `vendor`, `target` | go with the results page, which alone read them |

Which shops are scanning now stays as it is: one scan at a time for each shop.

## Scan result (flashed once as `scan`)

| Field | Type | Notes |
|---|---|---|
| `at_ms` | number | when the scan ended, by the server's clock |
| `account_id` | string | the account it signed in with; adding a plug uses the same |
| `target` | string or null | the one address scanned; null is the whole network |
| `found[]` | list | in the order the scan gave |
| `found[].mac`, `ip`, `model` | string | as today |
| `found[].driver` | string or null | null: this type is not supported |
| `found[].registered` | boolean | registered in any shop when it was found |

`registered_device_id` and `machine_name` are no longer sent: the page's own plugs say both (research R4).

## A plug found, as shown

Worked out on each draw from the scan result and the page's `devices` and `machines`:

| Shown as | When | Offers |
|---|---|---|
| Registered, with its machine's name or "Not assigned" | the page has a plug with this MAC | nothing |
| Registered, "Not assigned" | not on the page, but `registered` is true (another shop has it) | nothing |
| Not supported | not registered and `driver` is null | nothing |
| New | otherwise | machine, Add this plug |

A plug goes from New to Registered when the server has added it, never before.

## Stages of the scan pop-up

| Stage | Comes from | Goes to |
|---|---|---|
| Form | opening; Scan again; password saved | Results, when the scan ends; Password, when the account is refused; stays, on any other refusal |
| Password | Form | Form, with what was typed, once saved |
| Results | Form | Form, by Scan again; closed, by Done |

Held by the pop-up for as long as it is open: the account and address typed, the scan result, and the machine chosen
for each plug not yet added. Nothing is held when it closes. A password is held only by its field.

## What needs a look (Status)

Machines whose status is Offline, No reading or No plug, as today. Grouped on each draw from the live statuses:

| Group | Key | Order |
|---|---|---|
| Offline, password refused | the cause and the plug's account | first |
| Offline, any other cause | the cause | first |
| No reading | the cause | then |
| No plug | the status | last |

A group is gone when its last machine leaves it. Each plug that Status is sent gains `account: { id, login }`; the login
is shown only in the row of a refused password.

## Fit a plug (Status)

| Choice | Holds | First chosen |
|---|---|---|
| Plug | the unassigned plugs, in the order of the page, disabled ones too | the one it was opened from, or the first |
| Machine | the active machines: those without a plug, then the others, each in the order of FR-031 | the one it was opened from, or the first |

Held by the form while it is open. Power beside a plug follows the live readings. A plug that is no longer unassigned
leaves the list, and the first one left is chosen.

## Rules

- Fit a plug is offered on a machine without a plug when there is an unassigned plug, and else leads to the scan.
- Choose machine is offered when the shop has an active machine, and else is Add a machine.
- A machine can be chosen for a plug found when it is in use, has no plug, and is not chosen for another plug found.
- The scan and adding by hand are offered only when the shop has an account.
- The header says "a password is needed" when at least one account's status is `needs_password`.
- Every rule on saving stays on the server, as today.
