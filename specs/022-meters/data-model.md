# Data Model: Meters Instead of Plugs, With or Without an Account

Migrations are edited in place, as nothing is deployed. All tables have their shop. SQL stays portable to PostgreSQL.

## Names

| Today | New |
|---|---|
| `devices` | `meters` |
| `machine_devices`, `device_id` | `machine_channels`, `channel_id` |
| `device_id` in `readings`, `readings_minute`, `cycles`, `unrecognised_activity` | `channel_id` |
| `device_id` in `events` | `meter_id`, and `channel_id` beside it |
| event `plug_restarted`, `wrong_device`, `device_disabled`, `device_enabled` | `meter_restarted`, `wrong_meter`, `meter_disabled`, `meter_enabled` |
| cause `plug_unreachable`, `plug_error`, `plug_restarted` | `meter_unreachable`, `meter_error`, `meter_restarted` |
| end of a cycle `plug_changed` | `meter_changed` |
| change history `device` | `meter` |
| driver `tapo.p110m`, `fake.plug` | `tapo`, `simulated` |
| in the code `Plug`, `Assignment` | `Meter`, `Fitting` |
| status `no_plug` | `no_meter` |

`vendor_accounts`, `relay_on`, `relay_off` and the entity `assignment` stay (research R1). Triggers and indexes follow
their tables.

## Changed tables

### `meters` (was `devices`)

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id`, `mac`, `last_ip`, `enabled`, `created_ms` | | as today; `mac` is unique on the whole server |
| `driver` | TEXT, required | a name in the registry |
| `model` | TEXT, required | the code the meter gave, as "SNSW-001P16EU"; never typed |
| `name` | TEXT, optional | the name in its maker's app when it was added, at most 64 characters |
| `account_id` | TEXT, optional | an account of the same shop |
| `password_ct`, `password_nonce` | BLOB, optional | the meter's own password, sealed with the meter's id; nonce of 24 bytes |
| `password_set_ms` | INTEGER, optional | when that password was saved |
| `password_status` | TEXT, required, `ok` | `ok` or `needs_password`; for its own password only |
| `open` | INTEGER, required, 0 | 1 when the last reading said that the meter asks for no password though it can have one |

Checks: the three password columns are all empty or all filled. An account and a password of its own are never both
there. `needs_password` with no password means that the meter asks for one and none is known.

`open` is written with the meter, and later by the recorder when a reading says otherwise. It is no entry in the change
history, because nobody did it here.

### `vendor_accounts`

The check on `vendor` goes, so that another maker needs no migration. The action takes only the vendor that the meter's
driver names, and a driver without accounts gets none. The maker's name comes from the registry. An account stays when
its last meter goes, and is offered again (edge case).

### `machine_channels` (was `machine_devices`)

`channel_id` instead of `device_id`. The two unique indexes stay: one open row for each machine and for each channel.

### `readings`, `readings_minute`

`channel_id` instead of `device_id`, also in the key. `relay_on` and `relay_off_any` may be empty: the channel has no
switch. `readings.power_w` stays zero or more: the size of what was read, without its sign (research R13).

### `events`

| Column | Rule |
|---|---|
| `meter_id` | as `device_id` was: empty only for `clock_adjusted` and `storage_low` |
| `channel_id` | filled for what concerns one channel: `relay_off`, and a `gap` of a channel that tells nothing |
| `machine_id` | the machine, when the event concerns exactly one. Empty for a whole meter with several |

A loss of a channel is every `gap` and `relay_off` of its meter with that channel or with none. The index of open events
is on `meter_id`, `channel_id` and `kind`.

### `cycles`, `unrecognised_activity`

`channel_id` instead of `device_id`. A machine that gets another channel ends its open cycle with `meter_changed`, as a
new plug did.

## New table

### `meter_channels`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | PRIMARY KEY |
| `shop_id`, `meter_id` | TEXT, required | a meter of the same shop |
| `number` | INTEGER, required | from 1; unique within the meter |
| `reversed` | INTEGER, required, 0 | 1 when the last power of 5 W or more was below zero |

Written once with the meter, by what the first reading had. Rows are never added or removed later. Only `reversed`
changes, and is no entry in the change history, because nobody did it.

## Rules on save

| Rule | Answer |
|---|---|
| The address answers and is a supported meter | 422 `nothing_there`, `not_a_meter`, `unsupported_model` on `ip` |
| The MAC address is the one that was chosen | 409 `other_meter`: "Another meter answers there now. Look again." |
| No meter has this MAC address | 409 `mac_taken`, and in another shop 409 `other_shop` |
| The account is of this shop and of the meter's maker | 422 on `account_id` |
| A new account is not there already | 422 `username_taken` on `username` |
| The meter took the sign-in | 422 `password_refused` on `password`; 422 `locked` there, with the minutes |
| The saved password of the account was refused, and a new one came with `account_id` | it is tried on this meter, and saved for the account when taken; else as the row above |
| It measures at least one thing | 422 `no_channels` on `ip` |
| The machine is of this shop and active | 422 on `machine_id` |
| The machine or the channel is free, or the move was confirmed | 409 `machine_taken` or `channel_taken`, with the names |

What needs the network is done before the transaction, and what the database knows is checked in it. The meter, its
channels, a new account or a new password of a saved one, and the fitting are one transaction with their entries in the
change history.

## States

**Of a meter**: Recording, Gap with a cause, Disabled. **Of a channel**: that of its meter, unless the meter is
Recording. Then it is Recording, Gap (`meter_error`) or Switched off. A machine takes the state of its channel, and the
order of its statuses (009) is unchanged.

| Situation | Event | Machines shown |
|---|---|---|
| nothing answers for longer than the limit | one `gap`, no channel | all of the meter Offline |
| one channel tells nothing for as long | one `gap` with the channel | that one Offline |
| the switch of a channel is off | `relay_off` with the channel | that one Switched off |
| the password is refused | one `gap`, `auth_failed` | all of the account or the meter |
| another meter answers at the address | `wrong_meter` | all of the meter Offline |

**Of a sign-in**, as shown in the details:

| Type of meter needs | Stored | Shown |
|---|---|---|
| an account | account | login, maker, when the password was set, how many other meters use it |
| its own password | password, `open` 0 | "Password set on 25 Dec 2026" |
| its own password | nothing, `open` 0 | "A password is needed" |
| its own password | `open` 1, with a password or without | "No password set. Anyone on this network can switch this meter.", or for a model without a switch "No password set. Anyone on this network can change its settings." |
| nothing | nothing | "No sign-in needed" |

## Change history

| Entity | Action | Data |
|---|---|---|
| `meter` | Create | MAC address, driver, model, number of channels, IP address, login of the account if any |
| `meter` | Enable, Disable, AddressChange | as today |
| `meter` | SetPassword, StatusChange | that it was set, or whether one is needed; never the password |
| `account` | Create, SetPassword, StatusChange | as today; the password is never there |
| `assignment` | Assign, Unassign | machine and channel; the channel's number only when the meter has several |

## A shop that was filled before

The rebuild (017) reads the old names when the old database has `devices`:

| New | From |
|---|---|
| `meters` | `devices`; `tapo.p110m` becomes `tapo`; an empty model becomes "P110M" |
| `meter_channels` | one row for each old plug: the plug's id, number 1 |
| `machine_channels` | open rows of `machine_devices`; `device_id` becomes `channel_id` |
| `events` | the last `device_disabled` of a disabled plug, as `meter_disabled` |

`vendor_accounts` is the same. Everything else that has a `device_id` is left out by the rebuild already.
