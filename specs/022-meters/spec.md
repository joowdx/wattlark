# Feature Specification: Meters Instead of Plugs, With or Without an Account

**Feature Branch**: `022-meters`

**Created**: 2026-12-25

**Status**: Approved 2026-12-25

**Input**: User description: "currently you are assuming all plugs need account. we could have something like Shelly
that don't need it. We could have a power meter from shelly. I think we need to rename it as a whole. Not just plugs
down from model. What should it be? And currently this looks like account and 'plugs' (to be renamed) are of the
same weight. The account is just an extension of the metering device we use. Not all metering we can use needs
accounts." Then, in answers: the name is Meters; add Shelly, "I have 1 currently running"; "I'd like the meter to be
several depending on how many the meter supports"; the account goes inside the meter; built after 021.

## Why

Wattlark measures machines with smart plugs of one maker, Tapo, and everything is built around that. The page is
called Plugs, no plug can be added without an account, and the account stands above the plugs as if it mattered as
much. A Shelly has no account. Some are no plugs either: they are wired in, or clamp around a wire, and some measure
two or three wires at once.

After this feature they are all **meters**. A meter is anything that tells the server how much power a machine uses.
How the server signs in is a detail of the meter, asked only when that meter needs it.

### Words

| Word | Meaning |
|---|---|
| Meter | the thing that measures: a smart plug, a box wired in, or one with clamps |
| Channel | one thing a meter measures. Most meters have one, and then the word is not shown |
| Account | the login of a maker's app that several meters share, as with Tapo |
| Meter password | a password that belongs to one meter, as with Shelly |

### The owner's Shelly

Found on the shop's network on 2026-12-25: a **Shelly Plus 1PM**, wired in, one channel, with a switch. It measures an
air conditioner. It needs no account, but a password was set on it. So there are three cases and not two: a shared
account, a password of the meter, and nothing.

### Rules this feature changes

| Rule today | With this feature |
|---|---|
| Setup has a tab Plugs (019) | The tab is Meters, in the same place |
| 019 AS2-1 to AS2-4, 005 AS1-5: accounts are listed above the plugs, are added there, and without one there is no scan and no adding | There is no list of accounts. An account is made with its first meter, and Add meter is always there |
| 019 AS3-1 to AS3-9 and SC-002, 005 AS1-6 to AS1-9: two buttons, Scan the network and Add by hand, and by hand asks for the MAC address, IP address, plug type and account | One button, Add meter. It scans at once, and takes an IP address for a meter the scan did not find. The meter itself tells the rest |
| The type of a plug is shown and chosen by a name of the program, as "tapo.p110m" | Only names an owner knows, as "Tapo P110M" |
| 019 AS2-5, AS2-6, AS4-3, 009 AS2-2, 016 AS4-6: a refused password leads to the account's row | It leads to a meter that uses the account |
| 001 FR-009: every plug records the account it signs in with | Only one that needs an account |
| 005 AS3-5: a new password for an account is saved untried | It is tried first, and a refused one is not saved |
| 009 AS2-1, 019 AS4-2, AS4-5: a lost plug or a machine without one leads to the scan form | It leads to Add meter, which scans at once |
| 001 FR-003: a machine has one plug, a plug has one machine | A machine has one channel, a channel has one machine |
| 001 FR-010: the supported types are Tapo | Also Shelly |
| A scan is made with one account (001 FR-011) | A scan needs none. A sign-in is asked for the meter that is added |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Meters, with the account inside (Priority: P1)

Liza opens Setup. Where Plugs was, there is Meters. She sees her six meters and nothing else. She opens one and sees
which account it uses. The password of her Tapo app was changed, so she types the new one there, and it counts for
all six.

**Why this priority**: This is what was asked for, and it helps also without a Shelly.

**Independent Test**: With six Tapo meters on one account, open Meters. No account is listed. Open a meter, change the
account's password, and see that all six use it.

**Acceptance Scenarios**:

1. **AS1-1** **Given** any page of the site or the attendant app, **When** it speaks of the things that measure,
   **Then** it says meter. The word plug is only used for a kind of meter, as in "Smart plug".
2. **AS1-2** **Given** a shop with meters and accounts, **When** the owner opens Meters, **Then** the page lists only
   meters, and the line under the title counts only meters.
3. **AS1-3** **Given** a meter that uses an account, **When** the owner opens it, **Then** it shows the account's login,
   its maker, when the password was set, how many other meters use it, and New password.
4. **AS1-4** **Given** a new password for an account, **When** the owner saves it, **Then** the page has said for which
   meters it counts, and all of them use it.
5. **AS1-5** **Given** a meter that needs nothing, **When** the owner opens it, **Then** it says "No sign-in needed" and
   offers no account.
6. **AS1-6** **Given** the change history, **When** the owner reads entries about meters, **Then** they say meter, and
   each still has the same time, person and details as before.

---

### User Story 2 - Sign in only when a meter needs it (Priority: P1)

Liza bought a new meter. She presses Add meter. The site looks around the network, and there it is, with its maker and
model. She presses Add. It needs a password, so the site asks for one, and only for that. Her Tapo plug asks for an
account, and the one she already has is chosen. A third one asks for nothing. The fourth hangs on another part of the
network and is not in the list, so she types its IP address, and the site tells her what it is.

**Why this priority**: Without this, a meter without an account cannot be added at all.

**Independent Test**: In a new shop without any account, scan, and add three meters: one that needs an account, one
with a password and one with neither.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a shop with no account and no meter, **When** the owner opens Meters, **Then** the page offers
   Add meter, and says nothing of accounts.
2. **AS2-2** **Given** a scan that is done, **When** the meters found are listed, **Then** each has its maker, model,
   addresses and, when it tells one, the name it has in its maker's app.
3. **AS2-3** **Given** a found meter that needs an account, **When** the owner adds it, **Then** they choose an account
   of that maker or type a new one. When the shop has just one, it is chosen already.
4. **AS2-4** **Given** a found meter with a password of its own, **When** the owner adds it, **Then** they are asked for
   that password and for no login or account.
5. **AS2-5** **Given** a found meter that needs nothing, **When** the owner adds it, **Then** nothing is asked but the
   machine.
6. **AS2-6** **Given** a wrong password, **When** the owner adds the meter, **Then** it is not added, the form says that
   the meter refused the password, and what was typed elsewhere stays.
7. **AS2-7** **Given** a meter in use whose password was changed or newly set in its maker's app, **When** the server
   is refused, **Then** its machines show that the password was refused, and the way out leads to the field for it.
8. **AS2-8** **Given** several meters that one account's password does not open any more, **When** the owner looks at
   Status, **Then** it is one row with one way out, as in 019.
9. **AS2-9** **Given** a saved password, **When** anyone looks at a page, an export, the change history or the log,
   **Then** it is never there.
10. **AS2-10** **Given** the Meters page, **When** the owner presses Add meter, **Then** a form opens over the page and
    the scan starts by itself, with a field "Not in the list? Type its IP address" below what it finds.
11. **AS2-11** **Given** a meter that the scan did not find, **When** the owner types its IP address, **Then** the site
    asks the meter what it is and lists it as one found by the scan, with its maker, model and Add. The owner never
    types a MAC address and never chooses a type or a maker.
12. **AS2-12** **Given** an IP address where nothing answers, **When** the owner tries it, **Then** the form says so,
    asks to check that the meter is on and on the network, and keeps the address.
13. **AS2-13** **Given** an IP address of something that is no supported meter, **When** the owner tries it, **Then**
    the form says what it is when that is known, that it is not supported, and which meters are.
14. **AS2-14** **Given** an IP address of a meter the shop has, **When** the owner tries it, **Then** it is listed as
    added, with its machine.
15. **AS2-15** **Given** the form of Add meter, **When** the owner asks which meters work, **Then** they are listed by
    maker and model, as "Tapo P110, P110M, P115" and "Shelly Plus 1PM", and those not tried on a real one say so.
16. **AS2-16** **Given** a meter on another network of the shop than the server, **When** the scan runs, **Then** it is
    found by itself when that network has the same first two numbers as the server's, or begins with 192.168, and its
    router answers.
17. **AS2-17** **Given** a network that the scan does not find by itself, as 10.20.5, **When** the owner types its first
    three numbers under Add meter, **Then** it is saved for that shop and searched at once and by every later scan,
    until the owner removes it. Both are in the change history.
18. **AS2-18** **Given** a scan that is running, **When** the owner looks at the form, **Then** a bar shows how far it is,
    and the network searched now is named.
19. **AS2-19** **Given** a scan that is running, **When** the owner tries to close the form or the page, **Then** the
    form stays open and the browser asks first. Once the scan is done, or failed, both close as usual.

---

### User Story 3 - Measure a machine with a Shelly (Priority: P1)

Liza's electrician wired a Shelly behind Dryer 2. She adds it and gives it Dryer 2. From then on its cycles are
counted as those of any other machine.

**Why this priority**: The owner has one. It proves that a meter of another maker works as well as a Tapo.

**Independent Test**: Add the owner's Shelly Plus 1PM, read it for a day beside its own app, and compare. Play a
recorded wash through a simulated Shelly and see that the cycle is counted.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a Shelly Plus 1PM on the shop's network, **When** the owner scans, **Then** it is found and can
   be added. It can also be added by its address when the scan does not reach it.
2. **AS3-2** **Given** a Shelly that measures a machine, **When** the machine runs a load, **Then** the cycle is
   counted, and Status, the readings, the reconciliation and the Queue show it as for a Tapo.
3. **AS3-3** **Given** a Shelly that is unplugged, loses its network or has its switch turned off, **When** that
   happens, **Then** it is recorded with its cause, as for a Tapo.
4. **AS3-4** **Given** a Shelly that got another address on the network, **When** the server cannot reach it, **Then**
   it is found again by its hardware address, as for a Tapo.
5. **AS3-5** **Given** a Shelly with a switch, **When** the server uses it in any way, **Then** it never switches it.
6. **AS3-6** **Given** no internet, **When** the server reads a Shelly, **Then** it works, because it is read on the
   shop's own network.
7. **AS3-7** **Given** a Shelly of a model that is not supported, **When** a scan finds it, **Then** it is listed with
   its model and "Not supported yet", and cannot be added.

---

### User Story 4 - One meter for several machines (Priority: P2)

Liza buys a meter with two clamps. One goes around the wire of Washer 1, the other around that of Washer 2. She adds
the meter once and says which clamp is which machine.

**Why this priority**: The owner wants it, but the Shelly they have today has one channel.

**Independent Test**: Add a simulated meter with three channels, give two of them a machine, and run both machines at
the same time. Each cycle is counted for its own machine.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a meter with several channels, **When** the owner adds it, **Then** each channel is listed with
   its power now, and each can get a machine or stay free.
2. **AS4-2** **Given** two machines on one meter, **When** both run at the same time, **Then** each has its own readings
   and cycles.
3. **AS4-3** **Given** a machine on Channel 1, **When** the owner gives that machine another channel or meter, **Then**
   its earlier readings and cycles stay with it, and the free channel can get another machine.
4. **AS4-4** **Given** a meter with several machines that does not answer, **When** the owner opens Status, **Then** it
   is one row that names all of them, with one way out.
5. **AS4-5** **Given** a meter with one channel, **When** it is shown anywhere, **Then** no channel is mentioned.
6. **AS4-6** **Given** a machine without a meter, **When** the owner fits one, **Then** the free channels are offered,
   each with its meter and its power now.
7. **AS4-7** **Given** a meter with several machines, **When** the owner disables it, **Then** the page first names all
   machines that will not be counted.

### Edge Cases

- A meter answers at its address but does not tell its model before the sign-in: the form says which maker it is and
  asks for that maker's sign-in, and the model is shown after it.
- A meter that is off or not on the network cannot be added, as it cannot be asked what it is. The form says so.
- A meter without a password gets one later, or loses it after a reset: the server uses what the meter asks for. When
  it asks for one that is not known, it is AS2-7.
- A meter without a password: anyone on the shop's network can switch it, or change its settings when
  it has no switch. Its details say "No password set" and which of the two.
- A clamp fitted the wrong way round tells less than zero power: the cycle is counted by the size of the power, and the
  meter's details say that the clamp is the wrong way round.
- A machine on two or three phases: one channel measures one of its wires, and that is enough to see it run. Adding
  channels up is out of scope.
- One of several channels tells nothing: only its machine is Offline, and the others go on.
- A meter with a switch for each channel is switched off on one: only that machine is Switched off.
- A meter without a switch: Switched off is never said of it.
- An account that no meter uses: it is offered when the next meter of that maker is added, and nowhere else.
- The saved password of an account is refused while a meter is added: the form asks for the new one there, says which
  other meters it counts for, and saves it with the meter.
- A refused password is not tried again and again, because some meters lock themselves (001 FR-024).
- The same meter is found by its name on the network and by its address: it is listed once.
- A meter measures something that is no washer or dryer, as the owner's air conditioner: it can be added without a
  machine, and its power is shown.
- The scan finds a meter that another shop on this server has: it says so and cannot be added, as today.

## Requirements *(mandatory)*

### Functional Requirements

**The name**

- **FR-001**: Everything that measures a machine MUST be called a meter on every page, in the attendant app, in
  messages and in the change history. "Smart plug" MUST only name a kind of meter.
- **FR-002**: The renaming MUST reach all the way down, so that what an owner reads and what a developer reads is one
  word.
- **FR-003**: The renaming MUST NOT change any reading, cycle, figure or entry of the change history but its words.
- **FR-004**: The picture of the page MUST stand for all meters and not only for a plug. In the list each meter MUST
  have a picture of its kind: plug, wired in, or clamp.

**The page**

- **FR-005**: Meters MUST list meters only. An account MUST be shown only within a meter that uses it, and while adding
  a meter that needs one.
- **FR-006**: A meter's row MUST show its machine or machines, its model and its state. Its details MUST also show its
  addresses and how the server signs in.
- **FR-007**: The page MUST have one button to add a meter, Add meter, at all times and also without an account. A link
  that tells the owner to scan MUST open the same form.

**Signing in**

- **FR-008**: Each type of meter MUST say what it needs: an account, a password of its own when one is set, or nothing.
- **FR-009**: The site MUST ask only for what the meter needs, and only while adding it or when it was refused.
- **FR-010**: Several meters MUST be able to share one account. Before a new password for it is saved, the page MUST
  say for which meters it counts.
- **FR-011**: A sign-in MUST be tried before a meter is added, and a refused one MUST NOT be saved.
- **FR-012**: A password of a meter MUST be kept by the same rules as one of an account: encrypted, never shown again,
  and never in a log, an export or the change history (001 FR-005, FR-006).
- **FR-013**: When a password is refused, Status MUST show one row for each account or meter, with one way to the field
  for the new password.

**Shelly**

- **FR-014**: The Shelly Plus 1PM MUST be supported: found, added, read, found again at a new address, and its losses
  recorded with their cause, by the same rules as a Tapo.
- **FR-015**: Cycles, states and reconciliation MUST NOT depend on the maker of the meter.
- **FR-016**: The server MUST NOT switch any meter on or off, or change any of its settings (001 FR-032).
- **FR-017**: Meters MUST be read on the shop's network, without the internet or a maker's cloud.
- **FR-018**: A scan MUST find meters of all supported makers at once and MUST NOT need a sign-in. It MUST list
  unsupported ones that it recognizes as "Not supported yet".
- **FR-019**: A supported model that was never tried on a real one MUST say "Not tried yet" where it is added.

**Several channels**

- **FR-020**: A meter MUST have as many channels as it can measure. A machine MUST have at most one channel at a time,
  and a channel at most one machine.
- **FR-021**: Each channel MUST have its own readings, cycles, losses and state. One that tells nothing MUST NOT stop
  the others.
- **FR-022**: Changing the machine of a channel MUST keep the earlier readings and cycles where they were, and MUST be
  in the change history.
- **FR-023**: What stops a whole meter MUST be shown once, with all its machines.
- **FR-024**: Channels MUST only be shown for a meter that has more than one.

**For the next maker**

- **FR-025**: Adding another maker or model later MUST NOT change the pages, the counting or the way others sign in.

**Adding a meter**

- **FR-026**: Add meter MUST start the scan by itself, and MUST take an IP address for a meter the scan did not find.
- **FR-027**: The maker, model, MAC address and number of channels MUST be read from the meter. The owner MUST NOT be
  asked for any of them.
- **FR-028**: Makers and models MUST be named as on the box of the meter. A name the program uses for itself MUST NOT be
  shown anywhere. A simulated meter MUST be called "Simulated meter".
- **FR-029**: The form MUST list the supported meters.
- **FR-030**: The scan MUST find the other networks of the shop by itself where a router answers, MUST search those the
  owner added, and no network may be fixed in the program. Only private networks are searched. A meter that is lost on
  another network than the server's is looked for on that network too.
- **FR-031**: While a scan runs, the form MUST show how far it is, and MUST NOT close. A scan has
  5 minutes, enough for the most networks it searches.

### Key Entities

- **Meter** (was plug): what measures, with its maker, model, kind (plug, wired in, clamp), hardware address, last
  address on the network, and whether it is in use.
- **Channel**: one thing a meter measures. It has its own readings, and at most one machine at a time.
- **Account** (001): a login of a maker's app, shared by meters of that maker. Now optional.
- **Meter password**: belongs to one meter. Kept as secretly as that of an account.
- **Type of meter**: a supported model: what sign-in it needs, how many channels it has, whether it has a switch, and
  whether it was tried on a real one.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Going through every page and message of the site and the app, nobody finds the word plug for a meter in
  general.
- **SC-002**: The owner adds a meter that needs no sign-in in under 30 seconds after the scan, and one with a password
  in under 60.
- **SC-003**: Over 24 hours the energy of the owner's Shelly is within 3% of what its own app shows.
- **SC-004**: A Shelly has a stored reading for at least 99% of the seconds in which it could be reached, as a Tapo.
- **SC-005**: In 100% of the recorded loads, a load played through a simulated Shelly gives as many cycles as through a
  Tapo.
- **SC-006**: In 100% of tested cases with 2 and 3 machines on one meter, each cycle is counted for the right machine.
- **SC-007**: After the renaming every figure of a filled test shop is the same as before.
- **SC-008**: In 100% of tested cases no saved password can be found in a page, an export, the change history or a log.
- **SC-009**: Asked how to change the password of the Tapo app, an owner who has not seen the page finds the field in
  under 30 seconds.

## Assumptions

- "Rename it as a whole. Not just plugs down from model" is read as: the name changes on the screen and also in the
  data and the code beneath.
- Inside the program a meter's type is named after its maker, "tapo" or "shelly", and no longer after one model as in
  "tapo.p110m". The model is kept beside it. No old data depends on the old name.
- The name of the tablets stays Devices (019), which is why these are not called devices.
- The Shelly Plus 1PM is the only Shelly that can be tried now. Which others are supported, among them those with 2 and
  3 channels, is settled in the plan, and they say "Not tried yet".
- The owner's Shelly measures an air conditioner and stays there. It proves finding, signing in, reading and losses.
  Counting cycles is proved with recorded loads, until one is wired to a washer or a dryer.
- The owner types the Shelly's password on the site. It is never given in a chat or kept in the project.
- Out of scope: machines other than washers and dryers, solar and two-way power, gas and water meters, switching a
  machine on or off, and signing in to a maker's cloud.
- Built after 021 (photos of a service), which comes after 018 and 020. Pages that these add get the new name here.
- No shop has records that need converting.
- The constitution speaks of plugs in a few places. Its rules stay as they are and are read for all meters; its words
  are changed with this feature.
