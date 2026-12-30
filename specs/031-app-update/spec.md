# Feature Specification: Update the app from the app

**Feature Branch**: `031-app-update`

**Created**: 2026-12-31

**Status**: Approved by the owner on 2026-12-31, with the mock-up

**Input**: User description: "Just like our project bastion, can you create a feature where we have a button somewhere to
update the app? It should at least have a warning IF the server itself is supported for the update, otherwise the in-app
update checker should not proceed."

## Overview

Today a device gets a new app only by cable, from the computer that builds it. When the server is updated first, an old app
says `Update the app to send` and keeps its records, but nobody in the shop can do what it asks.

With this feature the app has an **Update** button. As in Bastion, it says which version is there and what is new, and
nothing is installed until someone taps **Install**. Unlike Bastion, a device belongs to a server, so the server is checked
first:

| The app finds | It says | Install |
|---------------|---------|---------|
| Nothing newer | The app is up to date | No |
| A newer app that this server supports | Version 0.4.0 is ready, and what is new | **Yes** |
| A newer app that this server does not support | Version 0.4.0 needs a newer server. Update the server first | **No** |
| A server that cannot be reached, or cannot say what it supports | Could not check, and why | No |

**Where the app comes from**: the shop's server hands it out. A device never goes to the internet, by the rule of the
project that the app talks only to the shop's server (constitution, principle I). Each version of the server brings the app
that belongs to it, so a shop without internet can update its devices too. When the server does have internet, it also looks
at the public list of releases, only to tell that a newer version exists.

**Where it goes**: where people look for it in other apps ([mock-up](mockups/app.html)). The app gets a Settings page, which it
does not have today:

| Place | What is there |
|-------|---------------|
| Settings, under About | App update, the version of the app and the version of the server |
| A banner on top of Sell, only when an update is ready | Later, or Update, which opens the page App update |
| The account sheet | Settings, Lock and Sign out. Highlight and Change PIN move to Settings |
| The yellow bar `Update the app to send` | The same bar as today; a tap opens App update |
| The bottom of the sign-in screen | The version; a tap opens App update |

App update is one page, the same from every place, and the only one with Install.

Out of scope: other changes to the look of the app; other new settings; a button that updates the server itself; updates that install without a tap; going back to an older app; the
Play Store; updating several devices from the website; leaving out a version.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 010, 013: the account sheet has Highlight, Lock, Change PIN and Sign out | It has Settings, Lock and Sign out; the other two are in Settings and work as before |
| 013: a tap on the yellow bar opens Waiting to send, and does nothing at sign-in and on the lock | When the app is too old, a tap opens the update, there too. The update says how many records wait |
| 017 FR-011: an update of the app keeps enrolment, sign-in, PINs and waiting records | Unchanged, and it holds for an update from the app too |
| A release is only the server | A release is the server and the app that belongs to it, with one version number |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Update the app with a button (Priority: P1)

The shop's server was updated last night. In the morning a banner on the tablet tells Ana that version 0.4.0 is ready.
She taps Update, reads what is new and taps Install. Android asks once if she is sure, and a minute later she sells on
the new app.

**Why this priority**: It is what was asked for. Without it each update needs a cable and the computer that builds the app.

**Independent Test**: Give a server a newer app than the one on an enrolled device. Update with the button, and compare what
the device had before and after.

**Acceptance Scenarios**:

1. **AS1-1** **Given** the server has a newer app that it supports, **When** someone opens App update in Settings, **Then**
   it shows the installed version, the new version, what is new, and Install.
2. **AS1-2** **Given** that offer, **When** they tap Install and agree to what Android asks, **Then** the new version is
   installed and opens, and the device is still enrolled, with the same PINs, sign-in and waiting records.
3. **AS1-3** **Given** the installed app is the newest that the server has, **When** they tap Check for an update, **Then** it says
   that the app is up to date and offers nothing.
4. **AS1-4** **Given** an app so old that the server refuses its records, **When** someone taps `Update the app to send`, or
   the same message at sign-in or enrolment, **Then** the update opens and works without signing in, and the records are
   sent after it.
5. **AS1-5** **Given** a sale that is not recorded yet, **When** they tap Install, **Then** the app says that this sale would be
   lost and does not install until the sale is recorded or cleared.
6. **AS1-6** **Given** Android does not yet let Wattlark install apps, **When** they tap Install, **Then** the app says what to
   allow, opens that setting, and goes on when they come back.
7. **AS1-7** **Given** an update is ready and no sale is open, **When** someone looks at Sell, **Then** a banner offers Later and
   Update. After Later it is away for 24 hours, and the dot stays.
8. **AS1-8** **Given** the account sheet, **When** someone opens Settings, **Then** Highlight and Change PIN are there and work as
   before, and About shows the version of the app and of the server.

---

### User Story 2 - Never an app that the server does not support (Priority: P1)

Version 0.5.0 is published, but the shop's server is still on 0.4.0. The tablet says that 0.5.0 needs a newer server, and
has no Install. Selling goes on as before.

**Why this priority**: The owner asked for it. An app that its server does not understand stops the shop from working.

**Independent Test**: Let the server know of a newer release than its own. Every way to the update shows the warning, and none
downloads or installs.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a newer release that needs a newer server, **When** someone opens App update, **Then** it names both
   versions, says to update the server first, and has no Install.
2. **AS2-2** **Given** the same, **When** the server also has an app for itself that is newer than the installed one, **Then**
   that one is offered, and the newer release is only mentioned on App update.
3. **AS2-3** **Given** an offer on the screen, **When** the server changes before Install is tapped, so that it no longer
   supports that app, **Then** nothing is installed and the warning shows.
4. **AS2-4** **Given** the server cannot be reached, or is too old to say what it supports, **When** someone checks, **Then**
   the app says so and offers nothing.
5. **AS2-5** **Given** an installed app that is newer than its server supports, for example after the server was put back to
   an older version, **When** App update is opened, **Then** it says that the server must be updated, and offers no older app.

---

### User Story 3 - The owner sees what is behind (Priority: P2)

Liza opens Devices on the website. Two tablets have the newest app, and one says `Update ready`. A line on top says that
Wattlark 0.5.0 is out and that the server comes first.

**Why this priority**: The server has to be updated before the devices, and only the owner does that. The button works
without this story.

**Independent Test**: With three devices on different versions and a newer release known, look at Devices.

**Acceptance Scenarios**:

1. **AS3-1** **Given** devices with different versions, **When** the owner opens Devices, **Then** each shows its version, and
   one for which the server has a newer app says `Update ready`.
2. **AS3-2** **Given** the server knows of a release newer than itself, **When** the owner opens Devices, **Then** it names the
   version and says to update the server first, then the devices.
3. **AS3-3** **Given** a server without internet, **When** the owner opens Devices, **Then** nothing about newer releases
   shows, there is no error, and AS3-1 still works.

---

### Edge Cases

- The connection drops during the download: the old app goes on, says why, and Install can be tapped again.
- The download is damaged, or is not from Wattlark: it is refused and deleted, with the reason.
- The device has too little room: it says how much is needed, and nothing changes.
- Someone taps No when Android asks: the old app goes on, and the offer stays.
- A photo or record is being sent when Install is tapped: it is sent again after the update, and counts once.
- Two devices update at the same time while others sell: selling does not get slower than its limits today.
- The installed app was signed with another key, such as one built on another computer: Android would refuse it, so the app
  says that this device needs help from whoever installs Wattlark. It never tells anyone to remove the app, because
  waiting records would be lost.
- The device's clock is wrong: only version numbers are compared, never dates.
- The apps from before this feature have no button. They are updated by cable one last time.

## Requirements *(mandatory)*

### Functional Requirements

**The button**

- **FR-001**: The app MUST have a Settings page, opened from the account sheet, with Appearance (Highlight), Security (Change PIN)
  and About (App update, the version of the app, the version of the server). Highlight and Change PIN MUST work as before.
- **FR-001a**: When an update is ready, Sell MUST show a banner on top with Later and Update. It takes its own room and covers
  nothing. Later MUST put it away for 24 hours. A dot on the account button and on App update MUST stay until the update is
  installed, and a screen reader MUST say it. A version that the server does not support MUST NOT bring a banner or dot.
- **FR-001b**: The sign-in screen MUST show the version of the app at the bottom, and a tap on it MUST open App update.
- **FR-002**: Every message that says the app is too old, in the bar, at sign-in, on the lock and at enrolment, MUST open the page App update. This MUST
  work without a sign-in, and for an app that the server otherwise refuses.
- **FR-003**: The app MUST check by itself at most once in 24 hours while the server can be reached, and when someone taps Check
  for an update. A check by itself that fails MUST NOT show anything.
- **FR-004**: The app MUST NOT interrupt selling with an update: no page or window opens by itself, and the banner MUST NOT show while a sale is open.
- **FR-005**: The offer MUST show the version and what is new, in words for the people in the shop.

**The server comes first**

- **FR-006**: Before it offers an app, and again right before it installs, the app MUST ask the server whether it supports that
  version. Only a clear yes counts. With a no, no answer, or an answer it does not understand, it MUST NOT go on.
- **FR-007**: When the server does not support a newer version, the app MUST name that version and the server's, say to update
  the server first, and offer no way around it.
- **FR-008**: Each version of the server MUST bring the app that belongs to it, and MUST support it.
- **FR-009**: A device MUST get the app only from its own shop's server, over the same protected connection as its records.
- **FR-010**: A server with internet MUST look at the public list of releases at most once a day. It MUST only read that list, and
  MUST NOT send anything about the shop. Without internet, everything else MUST work the same.

**Installing**

- **FR-011**: Nothing MUST be installed without a tap on Install. Anyone who holds the device may do it, as with the message
  today; it opens no records and changes no settings of the shop.
- **FR-012**: Before installing, the app MUST check that the download is whole, is Wattlark, is signed with the key of the
  installed one, and is newer. Otherwise it MUST refuse it, say why, and delete it.
- **FR-013**: The app MUST NOT install while a sale is not recorded. It MUST say so and offer to go back to it.
- **FR-014**: An update MUST keep the enrolment, sign-in, PINs, settings of the device and every waiting record (017 FR-011).
- **FR-015**: An update that fails or is stopped at any point MUST leave the old app working as before.
- **FR-016**: The app MUST show how far the download is, and selling MUST stay possible during it. It MUST be possible to cancel it.

**The owner and releases**

- **FR-017**: Devices on the website MUST show each device's version and whether an update is ready for it, and which newer
  release is known, with the order: server first, then devices.
- **FR-018**: The app and the server of one release MUST carry the same version number, and the app MUST show that number.
- **FR-019**: A release MUST fail as a whole when its app cannot be built, is not signed with the key of the shop's devices, or
  is not newer than the app of the release before.

### Key Entities

- **Release**: a published version, with its number, what is new, the server, and the app that belongs to it.
- **App on offer**: the app that a server hands out, with its version, size, and what proves that it is whole and real.
- **Answer of the server**: whether it supports a version, its own version, and the newest release it knows of.
- **Device**: as today, with the version of its app.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Someone in the shop updates a device in under 3 minutes, without a computer or help.
- **SC-002**: In every combination of older, equal and newer app and server that is tested, no app is installed that the server
  does not support.
- **SC-003**: Over 20 updates in a row, some of them cut off, no enrolment, PIN or waiting record is lost.
- **SC-004**: With the server's internet unplugged, a device still updates to the app of its server.
- **SC-005**: A person who has not seen the warning before can say, after reading it once, that the server must be updated first.

## Assumptions

- "The app" is the Android app on the shop's devices. The website needs no update of its own: it comes with the server.
- The app comes from the shop's server and not straight from the internet as in Bastion. The other way would need a change of
  the constitution, principle I, and would leave a shop without internet with no updates.
- Bastion can install without a question because it owns the device. Wattlark does not, so Android asks each time, and once to
  allow Wattlark to install apps.
- Releases stay on the project's public page, and are made as today by a version tag.
- The shop's devices trust the key that signs the app today. Releases need that same key, kept as a secret of the
  build service. Putting it there is a step for the owner, and it never enters the project or a chat.
- The first version with the button is put on each device by cable.
