# Feature Specification: First-Time Setup From Another Machine

**Feature Branch**: `023-remote-setup`

**Created**: 2026-12-26

**Status**: Approved 2026-12-26

**Input**: User description: "Another machine should be able to set up, because this is going to be deployed at a mini PC.
No display. No mouse, no keyboard. Only SSH. It does not make sense making it accessible only on localhost."

## Clarifications

### Session 2026-12-26

- Q: May the first person on the network to open the page make the owner account, or must they enter a one-time code that the
  server shows over SSH? → A: The code. "Only those with SSH can access."

## Overview

The shop's server is a mini PC with no display, mouse or keyboard. Whoever installs it reaches it only over SSH, so no
browser ever runs on it. Today the owner account can be made only in a browser on the server itself; every other machine
gets a page that says so and has no form. On the mini PC, setup can therefore not be done at all without a workaround.

With this feature the owner makes the account from a browser on any machine on the shop's network. Being at the server
machine no longer proves who the installer is; a one-time setup code does. The server shows it only in its own output, which
only someone with SSH access to the mini PC can read. The rule that only the server machine
may do it goes away, in the software and in every document that states it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The owner sets up the mini PC from a laptop (Priority: P1)

The owner starts the server on the mini PC over SSH and reads the setup code there. On a laptop or a phone on the shop's
network they open the server's address, enter the code, make the owner account and are signed in there.

**Why this priority**: Without it a server with no display cannot be used at all.

**Independent Test**: Start a server with no owner on one machine and read the code in its output. Using only a browser on
another machine, make the owner account and reach the first signed-in page.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a server with no owner, **When** someone opens any owner page of it from another machine on the
   network, **Then** they come to the setup page with its form: setup code, username, password, and the password again. The page says
   where the code is found.
2. **AS1-2** **Given** that form, **When** the owner fills it in with the right code and sends it, **Then** the owner account exists
   and that browser is signed in.
3. **AS1-3** **Given** that form, **When** the two passwords differ or a field breaks a rule, **Then** no account is made and
   the form says what to correct. The same code still works.
4. **AS1-4** **Given** a server with no owner, **When** someone opens it in a browser on the server machine itself, **Then**
   setup works there in the same way, code included.
5. **AS1-5** **Given** a server with no owner, **When** the setup page is opened from any machine, **Then** nothing on it says
   that setup must be done on the server machine.

---

### User Story 2 - Only someone with SSH access can become the owner (Priority: P1)

Anyone on the shop's Wi-Fi can open the setup page, but without the code from the server's output they cannot make the account.

**Why this priority**: The owner account controls everything. Without the code, a stranger on the network could take the server
before the owner does.

**Independent Test**: On a server with no owner, try setup from another machine with no code, a wrong code and the right code.
Only the last one makes the account.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a server with no owner, **When** it starts, **Then** its output shows the setup code and says that it is
   entered on the setup page.
2. **AS2-2** **Given** the setup form, **When** it is sent without a code or with a wrong one, **Then** no account is made, and the
   form says that the code is wrong and where the right one is found.
3. **AS2-3** **Given** 5 wrong codes from one machine within a minute, **When** that machine tries again, **Then** it is told to
   wait, even if the code is now right.
4. **AS2-4** **Given** a server with no owner, **When** it is started again, **Then** it shows a new code and the old one no longer
   works.
5. **AS2-5** **Given** the owner no longer sees the code on the screen, **When** they look at the server's output again over SSH,
   **Then** they find it there, or they start the server again and get a new one.
6. **AS2-6** **Given** an owner exists, **When** the server starts, **Then** it shows no setup code.

---

### User Story 3 - Setup closes for good once there is an owner (Priority: P1)

Setup is open to the network only until the owner account exists. From then on nobody can make another owner through it.

**Why this priority**: Opening setup to the network is acceptable only if it closes by itself.

**Independent Test**: Finish setup from one machine, then try the setup page and a setup request from a second machine and
from the server machine.

**Acceptance Scenarios**:

1. **AS3-1** **Given** an owner exists, **When** anyone opens the setup page, from any machine, **Then** they come to the
   sign-in page.
2. **AS3-2** **Given** an owner exists, **When** a setup request is sent anyway, from any machine and with any code, **Then** it is refused and no
   account is made or changed.
3. **AS3-3** **Given** two machines with the setup form open, **When** both send it with the right code, **Then** exactly one owner account is made,
   and the other person learns that the server is already set up.
4. **AS3-4** **Given** a server with no owner, **When** someone on another machine asks for anything other than setup, **Then**
   they get no shop data and can change nothing.

---

### Edge Cases

- **The code is typed with small letters, spaces or a dash**: it is accepted if the characters are right.
- **Someone with SSH access sets up the server before the owner does**: the owner sees a sign-in page they have no account for.
  No shop data exists yet, so the owner starts the server with an empty data folder and does setup again.
- **The change history is broken before setup**: setup is refused from every machine, as it is today on the server machine.
- **The connection drops while the form is being sent**: opening the server again shows either the form (nothing was made) or
  the sign-in page (the account was made).
- **The server restarts before setup is done**: setup is still open, with the new code.
- **A tablet tries to connect before there is an owner**: nothing changes; no tablet can be enrolled until an owner has signed in.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: While no owner exists, the server MUST let any machine that can reach it on the network open the setup page and,
  with the setup code, make the owner account.
- **FR-002**: Setup MUST follow the same field rules, messages and result on every machine, the server machine included.
- **FR-003**: Setup MUST make at most one owner account. Once it exists, setup MUST be closed to every machine, also when two
  requests arrive at the same moment.
- **FR-004**: The server MUST make the owner account only for a request that carries the current setup code. The code:
  - is made by the server at each start while no owner exists, cannot be guessed, and replaces the one before it;
  - is shown only in the server's own output, together with what it is for;
  - is never part of a page, of an answer to a request, or of the change history;
  - stops working when the owner account is made or the server stops;
  - is short enough to be copied by hand, and has no characters that are easily confused.
- **FR-005**: While no owner exists, the server MUST give other machines nothing but setup and what its page needs to be shown. The
  one exception is the check that the server runs: it MAY also tell how much space is left and whether the change history verified.
- **FR-006**: The rules of FR-001 to FR-005 and FR-010 MUST hold for every way of doing setup, not only for the page.
- **FR-007**: The message that setup must be done on the server machine MUST be removed everywhere it is shown.
- **FR-008**: The installation instructions MUST describe setup on a server without a display: start it over SSH, read
  the setup code in its output (also when it runs in Docker), then open its IP address in a browser on another machine.
- **FR-009**: Every document in force that limits setup or the server to its own machine until an owner exists MUST be changed
  to agree with this specification:

  | Document | What it says now |
  |---|---|
  | Constitution, Security and Data Constraints | The server listens on localhost only until an owner account exists |
  | 001 FR-028, and the setup row of its API contract | Only connections from the server's own machine until an owner exists; others are refused as "not local" |
  | 005 AS1-1, AS1-2, FR-002, FR-020, and its routes and quickstart | Setup in a browser on the server machine; others see an explanation |
  | 007 FR-006, and its contracts for compatibility, pages and commands | Localhost only until an owner exists |
  | README, "Docker" and "Using the screens" | Setup answers only the server machine |
  | PRODUCT.md, the first run | Setup only from the server machine |

  006 was superseded by 007 and stays as it is.

- **FR-010**: After 5 wrong codes from one machine within a minute, the server MUST refuse further attempts from it for the rest
  of that minute, as it does for sign-in.

### Key Entities

- **Setup code**: made by the server while no owner exists; proves that the person can read the server's output. It is used once.
- **Owner account**: the first account on a server and the only one that setup makes. Whether it exists decides if setup is open.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On a server with no display, mouse or keyboard, a person who has it running can make the owner account from another
  machine in under 2 minutes, with no tunnel, extra program or change of settings.
- **SC-002**: Out of 20 setup requests with the right code sent at the same moment from different machines, exactly 1 makes an account.
- **SC-003**: After setup, 100% of further setup attempts, from the server machine and from others, are refused.
- **SC-004**: Without the right code, 0 owner accounts are made, from the server machine and from others.
- **SC-005**: No document in force and no screen still says that setup is limited to the server machine.

## Assumptions

- The owner knows the server's IP address or can read it over SSH. The browser needs the IP address: a name that works for SSH,
  such as `minipc.local`, is refused unless it is the configured one, as on every page.
- Whoever can read the server's output over SSH is trusted to be the installer.
- The server is on the shop's own network and is not reachable from the internet.
- The password travels over the network the same way as it does at every later sign-in on the web. Making the web pages use an
  encrypted connection is a separate matter.
- The software is not deployed anywhere yet, so no existing installation has to be moved to the new rule.
- The setup form keeps its look and its fields; the setup code is the only field added.
- The constitution is amended with `/speckit-constitution` before planning, so that the plan is checked against the new rule.

## Out of Scope

- Making the owner account with a command over SSH.
- Getting back into a server whose owner password is lost.
- An encrypted connection for the web pages.
