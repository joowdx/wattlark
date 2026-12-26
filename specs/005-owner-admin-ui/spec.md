# Feature Specification: Owner Admin UI

**Feature Branch**: `005-owner-admin-ui`

**Created**: 2026-11-27

**Status**: Draft

**Changed by**: `022-meters`: see "Rules this feature changes" in [its spec](../022-meters/spec.md)

**Input**: User description: "Owner admin UI for the wattlark shop server: browser screens served by
the server itself on the shop LAN (no internet, no separate app) so the owner never has to send
JSON by hand. Covers everything spec 001 exposes: first-run setup, login/logout, shops, machines,
vendor accounts, scan and register plugs (whole network or one plug IP, for a plug on another
subnet), enable/disable devices, live status, the events list, and system health. Works on a phone
browser at the shop and on a desktop. Out of scope: cycle detection (002), sales and attendant
logins (003), reconciliation (004), remote access from outside the shop, history charts."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - From a fresh server to a recording plug, without JSON (Priority: P1)

The owner installs the server, reads the setup code in its output, opens the server in a browser on
any machine on the shop's network, creates the owner login with that code, adds the shop, adds a
washer, enters the TP-Link account, scans for plugs, picks the plug from the list and registers it
to the washer. The plug starts recording and the owner sees its power on screen.

**Why this priority**: This is the reason for the feature. Today every one of these steps means
typing JSON by hand; until it is screens, the owner cannot set up a shop alone.

**Independent Test**: On a fresh server with one reachable plug, a person who has never seen the
API, given the setup code, completes the steps using only the browser and sees the plug's live
power.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a server with no owner, **When** the owner opens it in a browser,
   **Then** a setup screen asks for the setup code from the server's output, a login and a password
   (entered twice) and, on success, signs the owner in.
2. **AS1-2** **Given** a server with no owner, **When** someone opens it from another machine,
   **Then** they get the same setup form, and it makes the owner only with the setup code (023).
3. **AS1-3** **Given** a signed-in owner with no shops, **When** they add a shop with a name and a
   time zone chosen from a list, **Then** the shop appears and becomes the current shop.
4. **AS1-4** **Given** a shop, **When** the owner adds a machine with a name and a kind (washer or
   dryer), **Then** it appears in the shop's machine list.
5. **AS1-5** **Given** a shop, **When** the owner adds a TP-Link account by typing its login and
   password, **Then** the account is listed with its login and status, and the password is never
   shown again anywhere.
6. **AS1-6** **Given** a shop with an account, **When** the owner starts a scan of the whole
   network, **Then** a progress indicator shows while it runs and each plug found is listed with
   its model, MAC, IP and whether it is already registered.
7. **AS1-7** **Given** a plug on another subnet that a whole-network scan does not find, **When**
   the owner enters that plug's IP address and scans it, **Then** that plug is found and listed.
8. **AS1-8** **Given** a found plug that is not registered, **When** the owner registers it and
   picks a machine (or none), **Then** the plug is registered, its first readings appear on the
   live screen within 5 seconds, and the plugs page lists it as registered.
9. **AS1-9** **Given** a scan where the plugs refuse the account's password, **When** the scan
   ends, **Then** the owner sees that the password was refused and is offered to re-enter it,
   not an empty result.

---

### User Story 2 - Watching the shop live (Priority: P1)

The owner opens the shop's status screen, on a phone at the counter or a desktop in the back, and
sees every machine with its plug's live power, voltage, current, relay state and how long ago the
last reading arrived. A machine that stops reporting shows a gap and its cause right away.

**Why this priority**: Seeing the machines is the owner's daily use of the server, and gaps are
the witness record the whole product rests on (constitution III).

**Independent Test**: With two plugs registered and one of them unplugged, the status screen
shows live numbers for the first and a gap with its cause for the second, without reloading.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a shop with recording plugs, **When** the owner opens the status screen,
   **Then** each machine shows power (W), voltage (V), current (A), relay on/off and the age of
   the last reading, and the numbers update at least every 2 seconds without reloading.
2. **AS2-2** **Given** a plug that stops answering, **When** the gap threshold passes, **Then**
   its machine shows "not recording" with the gap's cause in plain words (for example "plug
   unreachable", "relay switched off", "password refused") and when the gap started.
3. **AS2-3** **Given** the connection between the browser and the server drops, **When** it
   returns, **Then** the screen says it was disconnected, reconnects by itself and shows current
   values; stale numbers are never shown as live.
4. **AS2-4** **Given** a registered plug with no machine, **When** the owner views status,
   **Then** it is shown in an "unassigned plugs" group so it is not lost.
5. **AS2-5** **Given** an account whose password needs re-entry, **When** the owner views status,
   **Then** a banner names the account and links to re-entering its password.

---

### User Story 3 - Managing machines, plugs and accounts (Priority: P2)

The owner renames machines, retires a machine, moves a plug from one machine to another, disables
a plug that is out for repair and enables it again, re-enters an account password after changing
it at TP-Link, and adjusts the shop's name, time zone and gap threshold.

**Why this priority**: Needed within days of setup, but the shop records without it.

**Independent Test**: Each change is made from the screens and is visible after a page reload and
in the change history.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a machine, **When** the owner renames it or marks it inactive, **Then** the
   change shows in lists and the status screen.
2. **AS3-2** **Given** a plug assigned to machine A, **When** the owner assigns it to machine B,
   **Then** the screen asks for confirmation naming both machines, and after it, B shows the plug
   and A shows none.
3. **AS3-3** **Given** a plug assigned to another machine, **When** the owner tries to assign it
   elsewhere without unassigning it first, **Then** the screen explains which machine holds it
   instead of failing silently.
4. **AS3-4** **Given** an enabled plug, **When** the owner disables it, **Then** the screen asks
   for confirmation, the plug stops recording, and the status screen shows it as disabled (not as a
   fault).
5. **AS3-5** **Given** an account, **When** the owner enters a new password, **Then** the account's
   status and "password set" time update and plugs using it resume recording.
6. **AS3-6** **Given** a shop, **When** the owner changes the time zone or the gap threshold,
   **Then** the new value is saved; invalid values are refused with a message next to the field.

---

### User Story 4 - Reviewing what happened (Priority: P2)

The owner opens the events list to see gaps and other witness events (relay off, plug restarted,
address changed, wrong device, disabled/enabled, clock adjusted, storage low), filters by machine,
cause and time range, and reads each event's start, end, duration and detail in the shop's time
zone.

**Why this priority**: The record is only useful if the owner can read it; this is how they
check a suspicious day.

**Independent Test**: After provoking a gap and a relay-off on a bench plug, both appear in the
list, and filtering by that machine and cause narrows it to the right entries.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a shop with events, **When** the owner opens the events list, **Then** the
   newest events show first with kind, cause, machine, start, end (or "ongoing") and duration, in
   the shop's time zone.
2. **AS4-2** **Given** the events list, **When** the owner filters by machine, cause and a date
   range, **Then** only matching events show, and the filter stays in the page address so the
   view can be bookmarked or reloaded.
3. **AS4-3** **Given** more events than one page holds, **When** the owner asks for older ones,
   **Then** the next page loads after the last one shown, with no duplicates or skips.

---

### User Story 5 - Is the server healthy? (Priority: P3)

The owner sees, on every screen, a warning when storage is running low or the change history has
failed verification, and can open a system page showing free space, days of readings left, and
the result of verifying the change history on demand, plus the recent change history itself.

**Why this priority**: Rare but serious; the server already records these, the owner just has to
be told.

**Independent Test**: With storage faked low, the warning shows on every screen; running
verification on a tampered history shows where it breaks.

**Acceptance Scenarios**:

1. **AS5-1** **Given** storage is low, **When** the owner is on any screen, **Then** a warning shows
   the days of readings left and links to the system page.
2. **AS5-2** **Given** the system page, **When** the owner runs verification, **Then** it shows
   either "intact" with the number of entries, or "broken" with the first bad entry, and a broken
   history also shows a warning on every screen.
3. **AS5-3** **Given** the system page, **When** the owner opens the change history, **Then**
   entries show newest first with time, who, and what changed, and contain no passwords.

---

### User Story 6 - Signing in and out (Priority: P1)

The owner signs in from any device on the shop network and signs out when done. A session that has
ended sends them back to sign-in without losing the page they were on.

**Why this priority**: Every other story depends on it.

**Independent Test**: Sign in from a phone, sign out, and confirm protected screens send the
browser back to sign-in.

**Acceptance Scenarios**:

1. **AS6-1** **Given** an owner exists, **When** someone opens any screen without being signed in,
   **Then** they see the sign-in screen, and after signing in they land on the screen they asked
   for.
2. **AS6-2** **Given** a wrong login or password, **When** they submit, **Then** one message says
   the login failed without saying which part was wrong; after too many tries the screen says to
   wait.
3. **AS6-3** **Given** a signed-in owner, **When** they sign out, **Then** protected screens and
   the live feed stop working in that browser until they sign in again.

---

### Edge Cases

- A scan finds nothing: the screen says so and suggests scanning a single plug IP if the plug is
  on another network.
- The single-IP field gets something that is not an IPv4 address: refused next to the field.
- A found plug is already registered (same MAC): shown as registered with its machine, with no
  register button.
- A scan is started while another is running for the same shop: the owner is told a scan is
  already running, and no second scan starts.
- The owner registers a plug, but it never answers: it shows as not recording with its cause, not
  as missing.
- Two browser tabs change the same machine: the later save wins and both show the saved state on
  reload; no change is silently dropped from the change history.
- The change history is broken: screens that change configuration show that changes are refused
  and why, instead of a generic error.
- A plug's IP changes and the server re-finds it: the device list shows the new IP; a plug on
  another subnet that changes IP shows as unreachable with a hint to scan its new IP.
- Very narrow screens (phones, 360 px wide): every screen is usable without sideways scrolling.
- Times near a daylight-saving change in the shop's time zone are shown correctly.
- The server restarts while screens are open: they show disconnected, then recover.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The server MUST serve all screens itself on the shop network; screens MUST NOT load
  anything from the internet (fonts, scripts, styles, images).
- **FR-002**: The first-run setup screen MUST be offered only while no owner exists, to a
  browser on any machine on the shop network, and MUST make the owner only with the setup code that
  the server shows in its own output (023).
- **FR-003**: Every screen except sign-in and setup (and the page's static files) MUST require a signed-in
  owner.
- **FR-004**: The owner MUST be able to create shops (name, time zone from a list) and edit name,
  time zone and gap threshold, and switch between shops when there are several.
- **FR-005**: The owner MUST be able to add machines (name, kind washer or dryer), rename them,
  mark them inactive or active, and assign, move or unassign a plug.
- **FR-006**: The owner MUST be able to add vendor accounts (vendor, login, password) and re-enter a
  password. Password fields MUST be masked, MUST NOT be pre-filled, and a stored password MUST
  never be sent to the browser.
- **FR-007**: The owner MUST be able to scan the whole network or one IPv4 address for plugs, with a
  chosen account, and see found plugs with model, MAC, IP and registered/unregistered.
- **FR-008**: The owner MUST be able to register a found plug, optionally to a machine, in one step
  from the scan results, and also by typing its MAC and IP when it was not found.
- **FR-009**: The owner MUST be able to enable and disable plugs; disable and plug moves MUST ask
  for confirmation.
- **FR-010**: The status screen MUST show per machine (and for unassigned plugs) power, voltage,
  current, relay state, age of the last reading, recording/not-recording/disabled, and for an open
  gap its cause and start time, updating without reload at least every 2 seconds.
- **FR-011**: Gap and event causes MUST be shown in plain words, never as internal codes alone.
- **FR-012**: The status screen MUST show when its live connection is lost and reconnect on its
  own; values older than the gap threshold MUST be marked stale.
- **FR-013**: The events screen MUST list events newest first with kind, cause, machine, start,
  end/ongoing, duration and detail; filter by machine, cause, kind and date range; page through
  older events; and keep filters in the page address.
- **FR-014**: All times MUST be shown in the shop's time zone, labelled with it.
- **FR-015**: Every screen MUST show a warning while storage is low or the change history is
  broken, linking to the system page.
- **FR-016**: The system page MUST show free space, days of readings left, a button to verify the
  change history with its result, and the change history newest first, paged.
- **FR-017**: Every refused action MUST show the server's reason next to the field or action it
  concerns (for example name taken, invalid time zone, plug assigned elsewhere, password refused,
  changes refused because the change history is broken).
- **FR-018**: Screens MUST be usable on a phone (360 px wide, touch) and a desktop browser.
- **FR-019**: Screens MUST be usable with the keyboard alone and readable by a screen reader
  (labelled fields, buttons and status changes).
- **FR-020**: Screens MUST NOT add any capability the server's API does not already enforce; every
  rule (owner only, setup only with the code, append-only history) stays enforced by the server, so the UI
  cannot bypass it.
- **FR-021**: Sign-in MUST show one generic failure message and tell the owner to wait when
  attempts are rate-limited; sign-out MUST end the session in that browser.
- **FR-022**: Forms MUST NOT be submitted twice by double-clicking or slow networks; a submit in
  progress shows that it is working.

### Key Entities

No new stored data. The screens show the entities of 001: shop, machine, vendor account (login,
vendor, status, password-set time; never the password), device/plug (MAC, model, last IP, enabled,
assigned machine), live reading, event (gap or witness event with cause), storage estimate, and
change-history entry.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A person who has never used the server goes from a fresh install to a plug recording
  on a named washer in under 5 minutes using only the browser (meets 001 SC-006 through screens).
- **SC-002**: No step of setup or daily use requires a command line, a JSON body or a file edit,
  except reading the setup code in the server's output (023 FR-004).
- **SC-003**: A plug unplugged during viewing shows as not recording, with its cause, on the status
  screen within the gap threshold plus 3 seconds.
- **SC-004**: Live values on screen are never more than 2 seconds behind the server's latest
  reading while connected.
- **SC-005**: A known test password entered through the screens is found 0 times in any page,
  page address, browser storage, server response or log after entry.
- **SC-006**: Every screen works, with no sideways scrolling, at 360 px width and at desktop
  width, and passes an automated accessibility check with no serious issues.
- **SC-007**: With the server machine cut off from the internet, every screen loads and works.
- **SC-008**: The first status screen of a 20-machine shop shows data in under 2 seconds on the
  shop network.

## Assumptions

- The owner is the only role; attendant screens come with 003 pos-sales.
- Screens are reached on the shop network only, over plain HTTP like the API in 001; remote
  access and HTTPS are later features.
- The time-zone list is the server's own list of valid zones; the default suggestion is the
  browser's zone.
- "Scan one IP" is the answer for plugs on another subnet; sweeping a whole remote subnet is not
  in this feature.
- The gap threshold is edited in whole seconds within the range 001 accepts.
- History charts, cycle counts and sales views are out of scope (002–004); the status screen
  shows current values only.
- The screens are delivered inside the same server program, so installing the server installs the
  screens; no separate install step.
- English only for now; text is kept in one place so translation can be added later.
- Depends on 001 metering-core's API as built, including the scan `target` field.
