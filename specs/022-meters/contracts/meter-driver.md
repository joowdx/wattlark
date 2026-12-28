# Contract: Meter Drivers

What a maker's part of the program gives to the rest. It replaces the plug driver of 001. Everything outside a driver
knows only what is here (FR-015, FR-025). Lives in `src/services/meter_driver.rs` and `meter_finder.rs`.

## What a driver says of its models

| Field of `MeterModel` | Meaning |
|---|---|
| `name` | as on the box, without the maker: "P110M", "Plus 1PM" |
| `codes` | what the meter calls itself: "P110M", "SNSW-001P16EU" |
| `kind` | `Plug`, `Wired` or `Clamp` |
| `sign_in` | `Account`, `OwnPassword` or `Nothing` |
| `switch` | whether it can switch what it measures |
| `channels` | how many it can measure; shown before a sign-in only |
| `tried` | whether a real one was read with this server |

## `MeterDriver`

| Call | Gives |
|---|---|
| `name()` | `tapo`, `shelly` or `simulated`. Stored with the meter, never shown |
| `maker()` | the name to show: "Tapo", "Shelly", "Simulated" |
| `app()` | where its password is set: "the Tapo app", "the Shelly app" |
| `vendor()` | what an account belongs to: "tplink" for Tapo, none for a maker without accounts |
| `models()` | the list above |
| `retry_after_refusal()` | how long to wait before a refused password is tried again: Tapo 1 minute, Shelly 1 hour |
| `locked_for()` | how long a meter stays locked after too many wrong passwords: Shelly 5 minutes, Tapo none |
| `connect(address)` | a `MeterConnection`. Does not touch the network |

`MeterAddress` has the IP address, the MAC address wanted there when it is known, the time limit and `Credentials`: `Account { username, password }`,
`Password(password)` or `None`. A `Password` is never printed: its debug text is `***`.

## `MeterConnection`

One call, `read()`, that gives a `MeterRead`:

| Field | Rule |
|---|---|
| `mac` | upper case with colons |
| `model` | the code the meter gives |
| `running_s` | seconds since it started; none when it cannot be told |
| `open` | `true` when its model has a password of its own and none is set on it; else `false` |
| `channels` | one for each thing it measures, by number from 1, in order. Never empty |

A channel is a `Sample`, or `Silent` with a reason.

| Field of `Sample` | Rule |
|---|---|
| `power_w` | with its sign, a real number |
| `voltage_v`, `current_a` | none when the meter does not tell them |
| `relay_on` | none when the channel has no switch |

| `DriverError` | When |
|---|---|
| `Auth` | the sign-in was refused, or one is needed and none is known |
| `Locked` | too many wrong passwords; treated as `Auth`, but the form says to wait |
| `Unreachable`, `Timeout` | nothing answers |
| `Another(mac)` | another meter answers at the address; it is not signed in to, and the wanted one is searched |
| `NoChannels` | it answers, but measures nothing as it is set up |
| `Protocol` | anything else, with a reason that never has a password in it |

## `MeterFinder`

Needs no sign-in and never sends one.

| Call | Gives |
|---|---|
| `driver()` | whose meters it finds |
| `scan(time)` | all `Found` on the network within the time |
| `identify(ip, time)` | `Found`, or `Nothing`, or `SomethingElse` |
| `sweep(network, time)` | all `Found` by asking each address of the network, where no broadcast goes |

`Found` has the MAC address, IP address, the meter's own name if it tells one (at most 64 characters, control characters
removed), whether it asks for a password if known, and what it is: `Supported(model)`, `Unsupported(name)` or
`Unknown(sign_in)` when only the maker, and what it asks for, is known before a sign-in.

## Rules for every driver

Every driver and its simulated twin pass the same tests, in `tests/contract_meter_driver.rs`:

1. `read` gives the MAC address, model and all channels of the simulated meter, with the same numbers each time.
2. A wrong or missing password is `Auth`, and after the right one is given it reads.
3. A password that is not needed does no harm.
4. A meter that is gone is `Unreachable` or `Timeout`, within the time limit.
5. Nonsense in the answer is `Protocol` and never a wrong number. A number that is not finite is nonsense.
6. A silent channel leaves the others as they are.
7. After any error the next `read` starts anew and can succeed.
8. No request can switch the meter or change a setting: the simulated meter counts requests that are not in the
   driver's list, and the count is 0.
9. `identify` gives the same as `scan` for the same meter, and neither sends a password.
10. No error text, debug text or log line has the password.
11. A model without `switch` never gives a `relay_on`, and one whose sign-in is not `OwnPassword` is never `open`.

## Tapo (`src/support/tplink`)

As before in what is sent. `read` asks for the device's facts and its power in one session. `running_s` is the time
since its switch was closed, and none while the switch is off. The finder reads model, MAC address and way of signing in
from the answer to its question. A model such as "P110M(EU)" is "P110M".

## Shelly (`src/support/shelly`)

| Request | For |
|---|---|
| `GET /shelly` | what it is, whether it asks for a password. Needs no sign-in |
| `GET /rpc/Shelly.GetStatus` | reading |

These are all requests there are. Generation 2 and later. The answer's parts become channels:

| Part | Channel | Power | Switch |
|---|---|---|---|
| `switch:N` with `apower` | N + 1 | `apower` | `output` |
| `pm1:N` | N + 1 | `apower` | none |
| `em1:N` | N + 1 | `act_power` | none |
| `em:0` | 1, 2, 3 for a, b, c | `a_act_power`, … | none |

- `switch:N` without `apower` is a plain contact and no channel.
- A power that is `null` or missing, or `errors` with `power_meter_failure`, `ct_type_not_set` or an `out_of_range:` of
  the power, makes that channel `Silent`. The word differs by part: `apower`, `act_power`, `active_power`.
- `running_s` is `sys.uptime`. The MAC address is `sys.mac`, written with colons.
- The model and `open` are not in this answer. They come from `GET /shelly`: at the start of each connection, again
  after a refusal, and once an hour. `open` is true when `auth_en` is false.
- Sign-in: digest by RFC 7616 with SHA-256, name `admin`, and the realm, number and options the meter gave. The count
  rises with each request. 401 is answered once with the new number. A second 401 is `Auth`, and 429 is `Locked`.
- A first generation Shelly answers `GET /shelly` with `type` and no `gen`: `Unsupported("Shelly " + type)`.

## Simulated (`src/support/fake`)

For tests and trying out. Called "Simulated meter" wherever it is shown. It has models for each of the three ways to
sign in, with and without a switch, and with one to four channels. Its accounts belong to `simulated`. It can be told to
fail, be silent on a channel, lose its password or move to another address.

**On a check server**: with `WATTLARK_SIMULATED=true` the registry has only simulated meters, so nothing on the network
is asked and no real password is sent. Without it, as in a shop, it has none. They follow the real clock: two on one
account, one with a password of its own, one that needs nothing, one with three channels and two loads that run at the
same time, one model that is not supported, and one address of something else. Their addresses are private, 10.99.0.x.
Their logins and passwords stand in `src/support/fake/check_meters.rs` and open nothing real.
