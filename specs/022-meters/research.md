# Research: Meters Instead of Plugs, With or Without an Account

Answers for [plan.md](plan.md). The code was read on `master` at `0d9c809` (018 and 020 built, 021 planned only). Facts
about Shelly come from its technical documentation, from a published list of model codes, and from the open answer of
the owner's own meter, which was read without signing in and without changing anything.

## Findings

- **"Plug" is in about 300 files**: 115 in `src`, 52 in the site, 132 tests, 5 migrations, 2 comments in the app. No
  text of the app says it, but since `f828c8e` its sign-in reads the page pictures of `resources/pictures/`, as the
  site. On screen "device" already means a tablet, but in the database `devices` are plugs.
- **`Meter` is taken** in `services/plug_driver.rs` for one measurement. The real driver is called `tapo.p110m`.
- **One plug is one of everything**: one task in the recorder, one set of readings, one open machine. Readings, cycles,
  events and the live feed all carry `device_id`.
- **A scan signs in** to each plug that answers, though the answer itself already has the model and MAC address.
- **Nothing checks the sign-in when a plug is added.** The scan did that until now.
- **A rebuild (017) stops at a table it does not know.** Renamed tables, columns and stored words need a translation.
- **The owner's Shelly** answers `GET /shelly` without a password: Plus 1PM, `SNSW-001P16EU`, generation 2, firmware
  1.7.6, password set. Everything else answers 401 and asks for a digest sign-in with SHA-256.
- **It is on another part of the network** (172.27.50.x) than this computer (172.27.30.x). No scan from here reaches it,
  and typing its address does.

## R1. How far the new name goes

**Decision**: Every name in the code, database, routes, page and tests that says plug becomes meter. What today is
`devices` becomes `meters` with `meter_channels` below it. `vendor_accounts`, `relay` and `Vendor` keep their names. The
old addresses `/shops/{shop}/plugs` are not kept. The full list is in data-model "Names".

**Rationale**: FR-002 asks for one word from the screen to the data. "Relay" names a part that a Shelly has too, and
"vendor account" is not to be mixed up with a payment account or a person's account, which the code also has.

**Alternatives**: Only the screen: two words for one thing for ever, and `devices` stays wrong. Renaming account and
relay too: a larger change that nobody asked for.

## R2. Proving that the renaming changed nothing

**Decision**: Before the first renaming, a test fills a shop from fixed data at a fixed time: two weeks of readings,
cycles, losses, sales and changes. It writes all figures of all pages to a file kept in the project,
`tests/fixtures/figures_before_022.json`. After each step the same test compares. Only words and ids may differ, by a
short list in the test. Renaming is a commit of its own with no other change in it.

**Rationale**: SC-007, FR-003 and AS1-6. A file from before is the only witness that the change itself cannot move.

**Alternatives**: Trusting the existing tests: their expected values are edited in the same commit.

## R3. A meter, its channels, and what hangs on which

**Decision**: What reaches the network belongs to the meter: address, sign-in, wrong meter at the address, enabled.
What is measured belongs to the channel: readings, cycles, machine, switch. A meter with one channel has a row in
`meter_channels` too. Readings and cycles name the channel only, and an event names the meter and, when it concerns
one channel, also that.

**Rationale**: One path for one and for several channels (FR-015, FR-021). An outage of a whole meter is one event, so
it is shown once (FR-023), and a channel's losses are those of its meter and its own.

**Alternatives**: Each channel as a meter of its own: three connections to one box, three sign-ins, three outages.
Channel number beside the meter id in each table: two columns wherever one is enough.

## R4. The interface to a meter

**Decision**: Three small interfaces, in [contracts/meter-driver.md](contracts/meter-driver.md):

- `MeterDriver` says who it is, which models it knows and how long to wait after a refusal, and connects.
- `MeterConnection` has one call, `read`, that gives what the meter is and one sample for each channel.
- `MeterFinder` finds meters on the network and says what is at one address, both without a sign-in.

Each model is a row in the driver's list: name on the box, codes, kind, what sign-in, a switch or not, channels, tried
or not. The registry is asked for these. Drivers are called `tapo`, `shelly` and `simulated`.

**Rationale**: Principle IV, FR-025 and FR-028. The page gets names, kinds and needs from the registry, so another maker
is one new folder and one line in `app.rs`. `info` and `read` become one call, because a Shelly tells both at once.

**Alternatives**: A table of models in the database: it says nothing the program does not know. A trait for each kind
of sign-in: three cases of one enum are enough.

## R5. Where a meter's own password is

**Decision**: In the meter's own row, sealed with the same key and bound to the meter's id, as an account's is to its
own. A meter has an account, or a password of its own, or neither, and a check in the table forbids both.

**Rationale**: FR-012 with no new rule. Moving or renaming anything cannot give a password to another meter.

**Alternatives**: An account named "admin" for each Shelly: this is the thing the owner asked to be rid of.

## R6. Trying the sign-in before saving

**Decision**: Adding asks the address again what is there, compares the MAC address with the one chosen, signs in, and
reads once. Only then are the meter, its channels and a new account saved, in one transaction. The number of channels
is what this reading had. An account can only be made together with a meter, so `POST …/accounts` goes away.

A new password for a meter or an account is tried too, on the first of its meters that answers. A refused one is not
saved. When none answers, it is saved and the page says that it could not be tried.

When the saved password of an account is refused while a meter is added, the form asks for the new one, and it is saved
with the meter. An account that no meter uses is shown nowhere else, so its password could not be mended otherwise.

**Rationale**: FR-011, FR-027, AS2-6. The page's word is never taken for a model or an address.

**Alternatives**: Saving and letting the recorder find out: the owner has left the form by then.

## R7. Finding meters without a sign-in

**Decision**: One scan asks all finders at the same time, for 5 seconds, and joins what they find by MAC address.

- **Tapo**: the question on UDP 20002 as today. Model, MAC address and way of signing in are in the answer.
- **Shelly**: one question by mDNS for `_shelly._tcp` and `_http._tcp`, sent on each network interface. Whoever answers
  with "shelly" in the answer is asked `GET /shelly`, which needs no password and tells the rest. First generation
  ones, which only know the second name, are recognised that way as "Not supported yet".

Answers are used only to know whom to ask, so nothing has to take a DNS answer apart. The network interface is chosen
with `socket2`, which is in the build already.

**Rationale**: FR-018 and AS2-2. The owner's plugs and Shellys each answer in their maker's way.

**Alternatives**: Asking all 254 addresses for `/shelly`: slower, disturbs printers and tills, and sees one subnet
only. A crate for mDNS: another dependency for one question.

**Not proved yet**: that the owner's network passes mDNS on. It is tried with a computer on the Shelly's own network
(quickstart). If it does not, adding by address works, and only finding it again (R11) is lost.

## R8. An address that is typed

**Decision**: All finders are asked at the same time what is at that address. The answer is one of five: a supported
meter, one of a known maker that is not supported, a known maker whose model shows only after signing in, something
else, or nothing. "Something else" is an address that accepts or refuses a connection on port 80 but is no meter. Only
an IPv4 address of a private network is taken. An answer is cut off at 64 KB and 5 seconds.

A meter the shop has already and that is found at another address, by scan or by typing, gets that address at once.

**Rationale**: AS2-11 to AS2-14. The limits keep the server from being sent to other places. The last rule is the way
out for a meter on another part of the network, which no scan can find again.

**Alternatives**: Letting the owner choose a maker first: forbidden by AS2-11.

## R9. Talking to a Shelly

**Decision**: `GET /rpc/Shelly.GetStatus` once a second over HTTP, with digest sign-in (RFC 7616, SHA-256, name always
`admin`). The number the meter gave is used again with a rising count. A refusal with a new number is answered once
with that number, and a second refusal in a row is a refused password. The small HTTP client of the Tapo driver moves
to `support/lan_http.rs`, learns GET and gives back the headers it was sent. No new dependency.

A Shelly is only ever sent `GET /shelly` and `Shelly.GetStatus`. These two are the whole list in the code, and a test
with a simulated Shelly fails on any other request.

**Rationale**: FR-016 and AS3-5: what is not in the program cannot switch the air conditioner off. All components are
in one answer, so channels are measured at the same moment.

**Alternatives**: WebSocket: one lasting connection, but a new dependency and one of only six places the meter has.
MQTT or a script on the meter: both change its settings, which FR-016 forbids.

## R10. A refused password

**Decision**: A Tapo account is tried again once a minute, as today. A Shelly is tried again once an hour, or at once
when a new password is saved. When it answers that there were too many tries (429), it counts as refused, and the form
says to wait. How long, five minutes, is told by the driver, and no page knows it.

**Rationale**: A Shelly slows down after ten wrong passwords and locks for five minutes after forty, also for the
owner's own app. Once a minute would lock it within the hour. Once an hour still sees a password that was put back or
taken off.

**Alternatives**: Never trying again: a password put back in the app would need a person here too.

## R11. Finding a lost meter again

**Decision**: As today after 30 seconds, at most once a minute, but one search for each maker in a shop instead of each
account, and without a sign-in. The MAC address decides. The next reading checks it again.

**Rationale**: AS3-4. A meter without an account has to be found too.

**Alternatives**: None that keeps to the rules of 001.

## R12. The recorder with channels

**Decision**: One task for each meter, one reading of the meter a second, and one feed of cycles for each channel.

- An outage, restart, wrong meter, refused password and address are followed once for the meter, by today's
  `GapTracker`.
- Each channel has a `ChannelTracker` for two things: it tells nothing though the meter answers (a gap with cause
  `meter_error`), and its switch is off.
- While the whole meter is out, no channel starts a loss of its own.
- A channel that is missing from the answer tells nothing. One that is new in the answer is ignored.

**Rationale**: FR-021 and "only one poller may talk to a meter" (principle I). With one channel the events are the same
as today, which R2 proves.

**Alternatives**: A task for each channel: three requests a second to one box.

## R13. Less than zero power

**Decision**: The driver gives the power with its sign. The recorder stores its size. When the size is 5 W or more, the
channel remembers whether it was below zero, and the details of a clamp say "This clamp is the wrong way round.
Machines are still counted."

**Rationale**: The edge case of the spec. Under 5 W the sign is noise. Cycles and stored readings need no new rule.

**Alternatives**: Turning the direction in the meter: that is a change of its settings.

## R14. Switches

**Decision**: `relay_on` of a sample and a reading may be empty: this channel has no switch. Only `false` is Switched
off. The clamps of Shelly have a contact that is not in the measured wire, so they count as having none. A Shelly tells
how long it runs since its last start, and a Tapo since its switch was closed. The driver gives either as one number,
and a Tapo gives none while its switch is off, so the rule for a restart stays one.

**Rationale**: The edge cases of the spec. A wrong "Switched off" would hide a machine that runs.

## R15. Which meters are supported

**Decision**:

| Name on the page | Kind | Sign-in | Switch | Channels | Tried |
|---|---|---|---|---|---|
| Tapo P110M, P110 | plug | account | yes | 1 | yes |
| Tapo P115 | plug | account | yes | 1 | not yet |
| Shelly Plus 1PM | wired in | own password | yes | 1 | yes |
| Shelly Plus 1PM Mini, Pro 1PM, 1PM Gen3, 1PM Mini Gen3, 1PM Gen4, 1PM Mini Gen4 | wired in | own password | yes | 1 | not yet |
| Shelly Plus PM Mini | wired in | own password | no | 1 | not yet |
| Shelly Plus Plug S, Plus Plug IT, UK and US, Plug S Gen3, Plug US Gen4 | plug | own password | yes | 1 | not yet |
| Shelly Plus 2PM, Pro 2PM, 2PM Gen3, 2PM Gen4 | wired in | own password | yes | 2 | not yet |
| Shelly Pro EM, EM Gen3 | clamp | own password | no | 2 | not yet |
| Shelly Pro 3EM, 3EM Gen3 | clamp | own password | no | 3 | not yet |

All of them answer the same request in the same form, and differ only in the name of the part: `switch`, `pm1`, `em1` or
`em`. A 3EM that adds its three wires up still tells each of them, and they are its three channels. A 2PM that is set up
to move a shutter has no channels and is refused with that reason.

"Tried" is set by a person who read a real one with this server. P110M was, and Plus 1PM on 2026-12-28
(quickstart, US3). P110 is what the store has: on 2026-12-28 the owner said that its server shows their watts. One line
changes when somebody reads another model.

PM Mini Gen3 and EM Mini Gen4 are not in the list, because their documentation could not be read. They are "Not
supported yet", as is the first generation, which speaks another language.

**Rationale**: FR-014, FR-019, FR-020. The owner wants several channels and has none to try, so the page says so.

**Alternatives**: Only the Plus 1PM: story 4 could then not be used with any meter one can buy.

## R16. Add meter

**Decision**: One form over the page. It opens by the button or by `#add`, scans by itself, and has three faces: found
meters with the address field below, the sign-in and machine of the chosen one, and, for a meter with several channels,
the channels with their power and a machine for each. The meter is saved after the second. The third can be left, and
its channels then stay free.

**Rationale**: AS2-10, AS4-1. The power of a channel can only be read after signing in.

**Alternatives**: Keeping everything until the end: a sign-in held in the page, and two meanings of closing the form.

## R17. Status and the way out

**Decision**: The rows stay grouped by cause as in 019. A refused password is grouped by account, or by meter when it
has its own. The way out is `/shops/{shop}/meters#password-{meter}`, which opens that meter at the field. Every other
"scan" link goes to `#add`. A meter with several machines is one row that names them. The list of meters without a
machine has those with none at all. A free channel of a meter in use is no trouble and is offered where a machine is
fitted.

**Rationale**: FR-013, FR-023, AS2-8, AS4-4.

## R18. A shop that was filled before

**Decision**: The rebuild of 017 learns the old names: from which old table a new one is filled, how each column is
called there, and which stored words changed. An old plug becomes a meter with one channel, and the channel gets the old
plug's id. `tapo.p110m` becomes `tapo`. The changes are tested with the old database that 017 keeps for its tests.

**Rationale**: The spec asks for no conversion, but the rebuild of 017 is a promise, and without this it stops at
`devices`.

**Alternatives**: A migration that converts: not deployed, so migrations are edited in place as before.

## R19. The words of the constitution

**Decision**: "Plug" becomes "meter" wherever the constitution means all meters, as version 4.0.1. No rule
changes. The README and PRODUCT.md follow. Older specs stay as they were written, with one line in 001 and 019 that
points here.

**Rationale**: The last assumption of the spec. A change of wording is a patch by the constitution's own rules.

## R20. Order after 021

**Decision**: Built after 021 as the owner chose. 021 adds no plug, driver or account, so only two things are done
again: the list of tables of the rebuild and the scenario list of `tests/parity.rs`. Its app is version 8, so that of 022
is 9.

**Rationale**: Found by searching its plan, data model and tasks.
