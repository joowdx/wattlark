# Feature Specification: First-Time Setup From Another Machine

**Feature Branch**: `023-remote-setup`

**Created**: 2026-12-26

**Status**: Draft

**Input**: User description: "Another machine should be able to set up, because this is going to be deployed at a mini PC.
No display. No mouse, no keyboard. Only SSH. It does not make sense making it accessible only on localhost."

## Overview

The shop's server is a mini PC with no display, mouse or keyboard. Whoever installs it reaches it only over SSH, so no
browser ever runs on it. Today the owner account can be made only in a browser on the server itself; every other machine
gets a page that says so and has no form. On the mini PC, setup can therefore not be done at all without a workaround.

With this feature the owner makes the account from a browser on any machine on the shop's network. The rule that only the
server machine may do it goes away, in the software and in every document that states it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The owner sets up the mini PC from a laptop (Priority: P1)

The owner starts the server on the mini PC over SSH, goes to a laptop or a phone on the shop's network, opens the server's
address, makes the owner account and is signed in there.

**Why this priority**: Without it a server with no display cannot be used at all.

**Independent Test**: Start a server with no owner on one machine. Using only a browser on another machine, make the owner
account and reach the first signed-in page.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a server with no owner, **When** someone opens any owner page of it from another machine on the
   network, **Then** they come to the setup page with its form: username, password, and the password again.
2. **AS1-2** **Given** that form, **When** the owner fills it in correctly and sends it, **Then** the owner account exists
   and that browser is signed in.
3. **AS1-3** **Given** that form, **When** the two passwords differ or a field breaks a rule, **Then** no account is made and
   the form says what to correct, as it does today on the server machine.
4. **AS1-4** **Given** a server with no owner, **When** someone opens it in a browser on the server machine itself, **Then**
   setup works there in the same way.
5. **AS1-5** **Given** a server with no owner, **When** the setup page is opened from any machine, **Then** nothing on it says
   that setup must be done on the server machine.

---

### User Story 2 - Setup closes for good once there is an owner (Priority: P1)

Setup is open to the network only until the owner account exists. From then on nobody can make another owner through it.

**Why this priority**: Setup makes the account that controls everything. Opening it to the network is acceptable only if it
closes by itself.

**Independent Test**: Finish setup from one machine, then try the setup page and a setup request from a second machine and
from the server machine.

**Acceptance Scenarios**:

1. **AS2-1** **Given** an owner exists, **When** anyone opens the setup page, from any machine, **Then** they come to the
   sign-in page.
2. **AS2-2** **Given** an owner exists, **When** a setup request is sent anyway, from any machine, **Then** it is refused and no
   account is made or changed.
3. **AS2-3** **Given** two machines with the setup form open, **When** both send it, **Then** exactly one owner account is made,
   and the other person learns that the server is already set up.
4. **AS2-4** **Given** a server with no owner, **When** someone on another machine asks for anything other than setup, **Then**
   they get no shop data and can change nothing.

---

### Edge Cases

- **Someone else on the network gets there first**: see FR-004. In every case the owner notices, because their own setup
  leads to a sign-in page they have no account for. No shop data exists yet, so the owner stops the server over SSH, starts it
  with an empty data folder and does setup again.
- **The change history is broken before setup**: setup is refused from every machine, as it is today on the server machine.
- **The connection drops while the form is being sent**: opening the server again shows either the form (nothing was made) or
  the sign-in page (the account was made).
- **The server restarts before setup is done**: setup is still open.
- **A tablet tries to connect before there is an owner**: nothing changes; no tablet can be enrolled until an owner has signed in.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: While no owner exists, the server MUST let any machine that can reach it on the network open the setup page and
  make the owner account.
- **FR-002**: Setup MUST follow the same field rules, messages and result on every machine, the server machine included.
- **FR-003**: Setup MUST make at most one owner account. Once it exists, setup MUST be closed to every machine, also when two
  requests arrive at the same moment.
- **FR-004**: Before it makes the account, the server MUST [NEEDS CLARIFICATION: must the person show that they are the
  installer, with a one-time code that the server prints where only someone on SSH sees it, or may the first person on the
  network to open the page make the account?]
- **FR-005**: While no owner exists, the server MUST give other machines nothing but setup and what its page needs to be shown.
- **FR-006**: The rules of FR-001 to FR-005 MUST hold for every way of doing setup, not only for the page.
- **FR-007**: The message that setup must be done on the server machine MUST be removed everywhere it is shown.
- **FR-008**: The installation instructions MUST describe setup on a server without a display: start it over SSH, then open its
  network address in a browser on another machine.
- **FR-009**: Every document in force that limits setup or the server to its own machine until an owner exists MUST be changed
  to agree with this specification:

  | Document | What it says now |
  |---|---|
  | Constitution, Security and Data Constraints | The server listens on localhost only until an owner account exists |
  | 001 FR-028, and the setup row of its API contract | Only connections from the server's own machine until an owner exists; others are refused as "not local" |
  | 005 AS1-1, AS1-2, FR-002, FR-020, and its routes and quickstart | Setup in a browser on the server machine; others see an explanation |
  | 007 FR-006, and its contracts for compatibility, pages and commands | Localhost only until an owner exists |
  | README, "Docker" and "Using the screens" | Setup answers only the server machine |

  006 was superseded by 007 and stays as it is.

### Key Entities

- **Owner account**: the first account on a server and the only one that setup makes. Whether it exists decides if setup is open.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On a server with no display, mouse or keyboard, a person who has it running can make the owner account from another
  machine in under 2 minutes, with no tunnel, extra program or change of settings.
- **SC-002**: Out of 20 setup requests sent at the same moment from different machines, exactly 1 makes an account.
- **SC-003**: After setup, 100% of further setup attempts, from the server machine and from others, are refused.
- **SC-004**: No document in force and no screen still says that setup is limited to the server machine.

## Assumptions

- The owner knows the server's network address, because it is the one they use for SSH.
- The server is on the shop's own network and is not reachable from the internet.
- The password travels over the network the same way as it does at every later sign-in on the web. Making the web pages use an
  encrypted connection is a separate matter.
- The software is not deployed anywhere yet, so no existing installation has to be moved to the new rule.
- The setup form keeps its look and its fields, apart from what FR-004 may add.
- The constitution is amended with `/speckit-constitution` before planning, so that the plan is checked against the new rule.

## Out of Scope

- Making the owner account with a command over SSH.
- Getting back into a server whose owner password is lost.
- An encrypted connection for the web pages.
