# Feature Specification: Metering Core

**Feature Branch**: none (specs are committed on `master`; directory `specs/001-metering-core`)

**Created**: 2026-11-27

**Status**: Draft

**Changed by**: `022-meters`: see "Rules this feature changes" in [its spec](../022-meters/spec.md)

**Input**: User description: "001 metering-core: the recorder that is the foundation of the wattlark
laundry POS server. Many shops, each with many metered machines (washers, dryers). The owner
registers shops, vendor accounts and metering devices in the server, never in env files. Passwords
encrypted at rest, never returned. A device is identified by its MAC; its IP is only last-seen and
the plug is re-found on the LAN when the IP changes. Devices are reached through a driver chosen per
device (first: Tapo P110M, reading W, V, A). Every active device is polled about once per second,
independently, and every reading is stored per shop and device. Loss of metering is recorded as a
gap with a diagnosed cause and surfaced to the owner. Owner sees live readings and per-device
status. Offline-first. Out of scope: cycle detection, sales, reconciliation, dashboard UI."

## User Scenarios & Testing *(mandatory)*

Acceptance scenarios carry IDs (`US<story>-AS<n>`); per the constitution each ID gets at least one
automated test named after it.

### User Story 1 - Register a shop's plugs and record every reading (Priority: P1)

The owner sets up a shop: names it, adds the shop's TP-Link account, adds each washer and dryer as a
machine, scans the shop network, and registers the plug metering each machine. From then on the
server records every plug's power, voltage and current about once a second, with no further action,
including after the server restarts.

**Why this priority**: every later feature (cycles, reconciliation, tamper alerts) is computed from
these readings. Without them there is no independent witness.

**Independent Test**: register one plug on a machine, leave the server running for an hour, and
confirm a reading exists for nearly every second, attributed to the right shop and machine.

**Acceptance Scenarios**:

1. **US1-AS1** — **Given** a new server with an owner account, **When** the owner creates a shop,
   adds a TP-Link account, adds machine "Washer 1", scans the network and registers the plug found
   there to "Washer 1", **Then** readings for that plug start being stored within 10 seconds,
   each tagged with the shop, the machine and the plug.
2. **US1-AS2** — **Given** a registered plug that is reachable, **When** 10 minutes pass, **Then**
   at least 95% of the 2-second windows in that period contain a stored reading with power,
   voltage, current and relay state.
3. **US1-AS3** — **Given** recording is running, **When** the server is stopped and started again,
   **Then** recording resumes for every active plug without owner action.
4. **US1-AS4** — **Given** a plug already registered, **When** anyone tries to register a plug with
   the same hardware address again (in any shop), **Then** the registration is rejected.
5. **US1-AS5** — **Given** an account with a stored password, **When** the owner lists or views
   accounts, **Then** the response shows the login and when the password was last set, and never
   the password or any encrypted form of it.

---

### User Story 2 - Every loss of metering is recorded with its cause (Priority: P2)

Whenever the server stops receiving readings from a plug, it records a gap with when it started,
when it ended and the most likely cause, so the owner can tell a shop power cut or Wi-Fi outage
from a plug that was deliberately unplugged, switched off or bypassed.

**Why this priority**: attendants who want to hide a sale can try to blind the witness. A gap that
is not recorded, or recorded without a cause, is a loophole (constitution principle III).

**Independent Test**: with one plug recording, provoke each cause in turn (unplug the plug, power
off the router, stop the server, change the account password, switch the relay off at the plug's
button) and check that each produces one event with the matching cause.

**Acceptance Scenarios**:

1. **US2-AS1** — **Given** a plug recording, **When** the plug is unplugged for 60 seconds and
   plugged back in, **Then** one gap is recorded covering that time, with cause "plug restarted"
   (the plug reports it has been powered for less time than the gap lasted).
2. **US2-AS2** — **Given** a plug recording, **When** the plug drops off the Wi-Fi while the router
   stays reachable, **Then** a gap with cause "plug unreachable" is recorded and stays open until
   readings resume.
3. **US2-AS3** — **Given** a plug recording, **When** the server itself loses its network, **Then**
   the gap is recorded with cause "server offline", not blamed on the plug.
4. **US2-AS4** — **Given** a plug recording, **When** the server is stopped for 5 minutes and
   started again, **Then** a gap with cause "server stopped" covers those 5 minutes for every
   plug that was active.
5. **US2-AS5** — **Given** a plug recording, **When** the account password is changed in the
   TP-Link app, **Then** a gap with cause "authentication failed" is recorded, the account is
   marked as needing a new password, and the server retries no more than once a minute.
6. **US2-AS6** — **Given** a plug recording, **When** its relay is switched off at the plug,
   **Then** a "relay off" event is recorded from that moment until the relay is switched back on.
7. **US2-AS7** — **Given** a plug recording, **When** the plug answers with a correct reading but
   reports it has restarted since the previous reading (even within the gap threshold), **Then** a
   "plug restarted" event is recorded.
8. **US2-AS8** — **Given** any recorded gap or event, **When** anyone tries to edit or delete it,
   **Then** the attempt is rejected; gaps are only ever closed by the server when readings resume.

---

### User Story 3 - The owner sees live readings and device status (Priority: P3)

The owner opens the server on the shop network and sees, for every machine in a shop: its plug,
the latest power, voltage and current, when the last reading arrived, and whether it is recording,
in a gap (with cause), relay off, or disabled. The owner can also list past gaps and events for a
shop, machine or time range.

**Why this priority**: recording works without it, but the owner needs to see that the witness is
alive and to review interruptions.

**Independent Test**: with two plugs registered and one unplugged, request the shop's status and
check one shows live values updating every second or two and the other shows an open gap with its
cause.

**Acceptance Scenarios**:

1. **US3-AS1** — **Given** plugs recording, **When** the owner requests the shop's status,
   **Then** each machine shows its latest reading no more than 2 seconds old.
2. **US3-AS2** — **Given** a plug in a gap, **When** the owner requests status, **Then** that
   machine shows the gap's start time and cause.
3. **US3-AS3** — **Given** recorded gaps and events, **When** the owner filters by shop, machine and
   time range, **Then** only matching entries are listed, newest first.
4. **US3-AS4** — **Given** the owner disables a plug, **When** status is viewed, **Then** the plug
   shows as disabled, and the disabling is recorded as an event naming the owner and the time.

---

### User Story 4 - A plug that changes address is found again (Priority: P4)

Shop routers hand out addresses that change. When a plug stops answering at its last known address,
the server searches the shop network for that plug's hardware address and resumes recording at the
new address on its own.

**Why this priority**: without it, every router reboot could silently blind the witness until the
owner notices; but the gap would still be recorded (Story 2), so it ranks after it.

**Independent Test**: change the plug's reserved address on the router, reboot the plug, and check
recording resumes at the new address with an "address changed" event.

**Acceptance Scenarios**:

1. **US4-AS1** — **Given** a plug recording, **When** it reconnects with a new address, **Then**
   recording resumes within 2 minutes, the new address is stored as last seen, and an "address
   changed" event records the old and new address.
2. **US4-AS2** — **Given** a plug's last-seen address, **When** a different plug (different hardware
   address) answers there, **Then** no reading from it is stored under the registered plug, and a
   "wrong device at address" event is recorded.

---

### Edge Cases

- Two plugs swap addresses after a router reboot: each is matched by hardware address, both keep
  recording under the right machine, and two "address changed" events are recorded.
- A plug is unplugged and plugged back in faster than the gap threshold: no gap, but the restart is
  still recorded (US2-AS7).
- The shop loses power: the server and plugs go down together; on return, one "server stopped" gap
  is recorded per plug for the outage.
- The server clock jumps (for example set by the network after an offline boot): readings keep the
  server's time; a jump of more than 60 seconds is recorded as a "clock adjusted" event with the
  size of the jump.
- The key that protects account passwords is missing or wrong at startup: the server still starts,
  marks affected accounts "password must be re-entered", records an "authentication failed" gap
  for their plugs, and never deletes or overwrites the stored passwords on its own.
- The relay is switched off and back on while the plug is unreachable: the plug cannot report it,
  and it looks the same as a power loss, so the gap is closed with cause "plug restarted" and the
  detail says a relay switch-off during the gap cannot be ruled out.
- A plug is registered while unreachable: registration succeeds and the plug shows an open gap
  until it is found.
- A machine's plug is replaced: the owner moves the machine to the new plug; readings before the
  change stay with the old plug, readings after it with the new one, and the change is recorded.
- Storage is nearly full: the owner is warned when free space drops below the space needed for 7
  more days of readings.
- A second server instance is started against the same data: it refuses to start, so a plug is
  never polled by two pollers.

## Requirements *(mandatory)*

### Functional Requirements

Shops and machines

- **FR-001**: The owner MUST be able to create shops with a name and time zone.
- **FR-002**: The owner MUST be able to add machines to a shop, each with a name and a kind
  (washer or dryer), and mark a machine inactive without deleting it.
- **FR-003**: A machine MUST have at most one metering plug at a time. Assigning a different plug
  MUST keep the history of which plug metered which machine and when, so every reading is
  attributable to the machine it was metering when it was taken.

Vendor accounts and secrets

- **FR-004**: The owner MUST be able to add vendor accounts (vendor, login, password) to a shop; one
  account may serve many plugs and a shop may have several accounts.
- **FR-005**: Account passwords MUST be stored encrypted, with the key kept outside the data store.
- **FR-006**: No response, log, export or error message MUST ever contain a stored password or its
  encrypted form. Accounts are shown with login, vendor and when the password was last set.
- **FR-007**: Plug addresses and passwords MUST NOT be read from environment configuration; the
  environment holds only bootstrap settings (data location, listen address, key location).

Devices

- **FR-008**: A plug MUST be identified by its hardware (MAC) address, unique across the whole
  system.
- **FR-009**: A plug MUST record its device type, the account it signs in with, its last-seen
  network address and the machine it meters.
- **FR-010**: Device types MUST come from a list of supported types (initially: TP-Link Tapo P110M);
  registering a plug of an unsupported type MUST be rejected with a message naming the type.
- **FR-011**: The owner MUST be able to scan the shop network and see each plug found with its
  hardware address, model, network address and whether it is already registered, and register a
  plug from that list.
- **FR-012**: When a plug does not answer at its last-seen address, the server MUST search the
  shop network for its hardware address and, when found, resume at the new address and record an
  "address changed" event.
- **FR-013**: Readings from a plug whose hardware address does not match the registered plug MUST
  NOT be stored under it; a "wrong device at address" event MUST be recorded.
- **FR-014**: The owner MUST be able to disable and re-enable a plug; each change is recorded as an
  event with who and when, and a disabled plug is not polled.

Recording

- **FR-015**: The server MUST poll every enabled plug about once per second and store each reading
  with shop, machine, plug, server timestamp, power (W), voltage (V), current (A) and relay state.
- **FR-016**: Plugs MUST be polled independently: a slow or unreachable plug MUST NOT delay the
  readings of any other plug.
- **FR-017**: Timestamps MUST come from the server clock, never from the plug or a client.
- **FR-018**: Recording MUST start for every enabled plug when the server starts, without owner
  action.
- **FR-019**: Only one poller may talk to a plug: a second server instance using the same data MUST
  refuse to start.
- **FR-020**: Stored readings MUST NOT be editable or deletable through any interface. Per-second
  readings are kept for 1 year; after that the server replaces them with per-minute summaries
  (average, minimum and maximum power, average voltage and current, energy, and whether the relay
  was off at any point), which are kept forever. Gaps and events are never thinned.

Witness events (gaps and other metering events)

- **FR-021**: When no reading has been stored for a plug for more than 10 seconds, the server MUST
  open a gap for it, and close it with the time readings resumed.
- **FR-022**: Each gap MUST carry one cause from: server stopped, server offline, router
  unreachable, plug unreachable, plug error (answered but the reading failed), authentication
  failed, plug restarted; plus a human-readable detail.
- **FR-023**: The server MUST also record these non-gap events: relay off (with start and end),
  plug restarted, address changed, wrong device at address, plug disabled/enabled, clock adjusted.
- **FR-024**: After an authentication failure the server MUST retry that account at most once a
  minute and mark the account as needing a new password until a reading succeeds.
- **FR-025**: Gaps and events MUST be append-only: never edited or deleted; an open gap is only
  closed by the server.

Visibility, access and history

- **FR-026**: The owner MUST be able to see, per shop, each machine with its plug, latest reading,
  time of last reading, network address and state (recording, gap with cause, relay off,
  disabled), refreshed at least every 2 seconds.
- **FR-027**: The owner MUST be able to list gaps and events filtered by shop, machine, cause and
  time range.
- **FR-028**: Every management action MUST require an owner login. The first owner account is
  created on first run, from any machine on the network, and only with the one-time setup code that
  the server shows in its own output (023). Until that account exists the server MUST give other
  machines nothing but setup.
- **FR-029**: Every change to shops, machines, accounts and plugs MUST be appended to a
  tamper-evident change history recording who, when and what changed (passwords excluded), and the
  history MUST be verifiable on demand and at startup.
- **FR-030**: Everything in this feature MUST work with no internet connection.
- **FR-031**: The server MUST warn the owner when free storage falls below what 7 more days of
  readings need.
- **FR-032**: The server MUST NOT switch any plug's relay on or off.

### Key Entities

- **Shop**: a laundry location; name, time zone. Everything below belongs to exactly one shop.
- **Owner**: a person with an individual login who manages shops and sees all data (attendants
  arrive with the POS feature).
- **Machine**: a washer or dryer in a shop; name, kind, active flag.
- **Vendor account**: login and encrypted password for a plug vendor; belongs to a shop; status
  (ok, needs new password).
- **Plug (metering device)**: identified by hardware address; device type, account, last-seen
  address, enabled flag.
- **Machine–plug assignment**: which plug metered which machine from when to when.
- **Reading**: one sample from a plug at a server time: power, voltage, current, relay state.
- **Witness event**: a gap or other metering event for a plug: kind, cause, start, end (open while
  ongoing), detail.
- **Change history entry**: who changed what, when, chained so tampering is detectable.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Over a 24-hour run with a reachable plug, at least 95% of 2-second windows contain a
  stored reading.
- **SC-002**: With 20 plugs registered and 5 of them unreachable, every reachable plug still meets
  SC-001.
- **SC-003**: In a scripted run of each cause in FR-022 and FR-023, the recorded cause matches the
  provoked cause in 100% of runs, and every interruption longer than 10 seconds appears as a gap.
- **SC-004**: After a plug's address changes, recording resumes within 2 minutes with no owner
  action.
- **SC-005**: Searching every response, log and export for a known test password finds it 0 times.
- **SC-006**: The owner can go from an empty shop to a recording plug in under 5 minutes.
- **SC-007**: Live power shown for a plug matches the TP-Link app's reading for the same moment
  within 2 W or 2%, whichever is larger.
- **SC-008**: Any edit to the change history is detected by verification in 100% of tampering
  tests.

## Assumptions

- One server runs per shop network, because plugs are only reachable on their own LAN. The data
  model still allows several shops on one server and a later central server (constitution VI).
- The owner is the only role in this feature; attendants and their logins arrive with 003 pos-sales.
- Owner screens are reached on the shop network; remote access from outside the shop is a later
  feature. This feature delivers the status and event information; the dashboard UI is 005.
- The P110M reports voltage and current locally to an authenticated client; this is confirmed by
  the first implementation task. If it cannot, voltage and current become optional and this spec is
  revisited.
- Plugs and the server share one network segment so that a network scan can find plugs.
- The vendor account is used only to sign in to the plugs locally; nothing in this feature calls a
  vendor cloud service.
- The Python bench recorder is never pointed at a plug in service (constitution I).
- The 10-second gap threshold matches the bench prototype and is a setting the owner can change.
- The server never controls relays; switching a plug off is something the system witnesses, not
  something it does.
