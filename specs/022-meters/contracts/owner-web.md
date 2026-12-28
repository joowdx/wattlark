# Contract: The Owner's Pages

Every control is a shadcn component. Targets are at least 44 pixels, from 360 pixels wide, readable in every highlight
and in light and dark. Forms open over the page, as in 019. Text is plain and says what to do.

## Setup, tab Meters

| Where | Text |
|---|---|
| Tab and title | Meters |
| Description | What tells the server when a machine runs. |
| Line under the title | "6 meters", "1 meter", "0 meters"; with a refused password "6 meters · a password is needed" |
| Button, always | Add meter |
| No meter yet | "No meters yet. Add one, and it is found on the shop's network." |

The picture of the tab is a gauge, and the sign-in of the site and of the app shows the same one. Nothing on the page
speaks of accounts (AS1-2, AS2-1).

### A row (`#meter-{id}`)

| Part | Shown |
|---|---|
| Picture | of its kind: plug, box with wires, or clamp; its name is read out: "Smart plug", "Wired in", "Clamp" |
| First line | its machine; with several, all names: "Washer 1, Washer 2"; with none, its own name, or "No machine" |
| Second line | maker and model: "Shelly Plus 1PM" |
| State | as today, and the power now for a meter without a machine |

The whole row is one button that opens the details. Order as today: by machine, those without one last.

### Details of a meter

| Part | Shown |
|---|---|
| Heading | maker and model, and the state |
| Machine | with one channel: the machine, power now, Change |
| Channels | with several: "Channel 1", its machine or "Free", power now, Change (AS4-5: only then) |
| Clamp the wrong way round | "This clamp is the wrong way round. Machines are still counted." |
| Addresses | IP address, MAC address |
| Sign-in | data-model "Of a sign-in"; New password where there is a password or can be one |
| At the end | Disable, or Enable |

**Disable** asks first: "Stop reading this meter? Washer 1 and Washer 2 will not be counted until you enable it again."
(AS4-7)

### New password

| For | Title | Text above the field |
|---|---|---|
| an account | New password for {login} | "This account opens 6 meters: Washer 1, Washer 2, …" (AS1-4) |
| a meter | New password for {maker and model} | "The one you set in {app}. It is for this meter only." |

| After saving | Text |
|---|---|
| taken | "Password saved." |
| refused | on the field: "The meter refused this password." |
| too many tries | on the field: "Too many wrong passwords. The meter is locked for a while. Try again in {n} minutes." |
| no meter answered | "Password saved. No meter answered, so it could not be tried." |
| the meter has no password set | "Password saved. This meter has no password set, so it could not be tried." |

`{app}` and `{n}` come from the meter's driver, as "the Shelly app" and 5. The pages know no maker (FR-025).

## Add meter

### 1. Looking

Opens and scans at once (AS2-10).

| Moment | Text |
|---|---|
| Scanning | "Looking on the shop's network…", a bar, and under it "Finding your networks…", then "Searching 172.27.50.x (2 of 3 networks)", then "Almost done…"; "Keep this open until the search is done." |
| Done | "3 meters found, 2 to add." and Scan again |
| None | "No meters found. Check that the meter is on and on the shop's network." |

A found meter has its picture, maker and model, own name if any, IP and MAC address, and:

| It is | At its right |
|---|---|
| supported | Add |
| supported, not tried on a real one | "Not tried yet", and Add |
| in this shop | "Added", with its machine |
| in another shop | "In another shop" |
| not supported | "Not supported yet" |

Below, always:

- Field **"Not in the list? Type its IP address"** with Find. The hint says "Shown in the maker's app."
- **Search another network**, which opens the networks the owner added, each with Remove, and the field "First three
  numbers of the network" with "Add and scan" (AS2-17).
- **Which meters work?**, which opens the list from the registry, by maker: "Tapo P110M", "Shelly Plus 1PM", and so on.
  Those not tried have "Not tried yet" behind them (AS2-15).

While it looks, the form does not close and the browser asks before it closes the page (AS2-19).

| The address | On the field; what was typed stays |
|---|---|
| nothing answers | "Nothing answers at 192.168.1.50. Check that the meter is on and on the network." |
| something else | "Something answers at 192.168.1.50, but it is not a meter this program knows." and the list opens |
| a meter that is not supported | is listed above with "Not supported yet", and the list opens |
| no address of a shop network | "Type an IP address of the shop's network, as 192.168.1.20." |

A meter found by its address is put at the top of the list and gets the focus.

### 2. The chosen meter

Heading: maker and model. Only what it needs is asked (FR-009).

| It needs | Fields |
|---|---|
| an account | Account: those of its maker, and "Another account". With one account it is chosen. With none, or another: Login and Password, "Those of {app}." |
| its own password | Password, "The one you set in {app}." |
| nothing | "No sign-in needed" |
| its model is not known yet | what it asks for, and "The model is shown after signing in." |

With one channel also **Machine**: "No machine yet" first, then machines without a meter, then the others with their
meter. Taking one from another meter asks, as today.

When the saved password of a chosen account is refused, the form stays and also has **Password**: "The saved password of
{login} was refused. Type the one you set in {app}." If other meters use the account, "It also counts for 5 other
meters: Washer 1, Washer 2, …" stands below it (FR-010). So an account that no meter uses is never a dead end.

Buttons: Add, Back. A refused password keeps the form as it is (AS2-6). After adding, a meter with one channel leads
back to the list, where it says "Added".

### 3. Several channels

"Which machine is on which channel?" Each channel has its power now, read once a second, and a machine: "Free" first.
The hint says "Turn a machine on to see which one it is." Buttons: Done, Later. Later leaves all channels free.

## Machines

"Plug" becomes "Meter" in the form of a machine. The choice has every free channel as "Tapo P110M · 0 W", and with
several channels "Shelly Pro EM · Channel 2 · 412 W" (AS4-6). Those in use come after, with their machine.

## Status

| Row | Text | Button |
|---|---|---|
| no answer | as today, with "meter": "Check that it has power, then look for it on the network." | Find meter → `#add` |
| password refused, account | "The password of {login} was refused." with all its machines | New password |
| password refused, own | "{maker and model} refused its password." with all its machines | New password |
| one channel tells nothing | "This meter answers, but tells nothing for {machine}. Check its clamp or wire." | none |
| no meter | "It is recorded once it has a meter." | Add a meter |

A meter with several machines is one row with all their names (AS4-4). The section of plugs without a machine is called
"Meters without a machine", and has those with no machine at all.

## Words elsewhere

| Today | New |
|---|---|
| Fit a plug, Take the plug off, Move this plug | Fit a meter, Take the meter off, Move this meter |
| No plug, No plug fitted, Plug assigned | No meter, No meter fitted, Has a meter |
| Plug offline, Plug restarted, Plug changed | Meter offline, Meter restarted, Meter changed |
| Plug, Plug on machine (change history) | Meter, Meter on machine |
| Plug {mac} (Events) | {maker and model} {mac}, with "Channel 2" only when it has several |
| details of an event: "plug relay switched off" and the like | the same with "meter" |

A test goes through all texts of the site, the server's labels and messages, and the app, and finds "plug" only in
"Smart plug", "unplugged" and in the names of models such as "Plus Plug S" (SC-001).
