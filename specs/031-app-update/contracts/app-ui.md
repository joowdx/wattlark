# Contract: the app

The look is the accepted [mock-up](../mockups/app.html). Words here are final unless the mock-up says otherwise.

## Settings

A page over the tabs, from the account sheet. Back closes it.

| Part | Rows |
|---|---|
| Appearance | Highlight |
| Security | Change PIN |
| About | App update (with the dot, or `Up to date`), App version, Server version |

The account sheet has Settings, Lock, Sign out. Highlight and Change PIN behave as before.
The server's version is the last one heard; `Not known` before that.

## App update

Over everything, from: Settings, the banner, the yellow bar, the bottom of sign-in, and the "too old" messages at sign-in,
on the lock and at enrolment. It asks the server when it opens.

| State | Says | Buttons |
|---|---|---|
| Checking | Checking | |
| Up to date | The app is up to date | Check for updates |
| Ready | Version 0.4.0 is ready, installed version, what is new, size; records that wait; a newer release, if known | **Install** |
| Server first | Version 0.5.0 needs a newer server. This server is 0.4.0. Update the server first | Check again |
| Server is older | This app is 0.5.0 and the server is 0.4.0. Update the server | Check again |
| Cannot check | Could not check, and why: no connection, or this server is too old to say | Check again |
| Needs help | This device needs help from whoever installs Wattlark. Waiting records stay on it | |
| Sale open | This sale would be lost. Record or clear it first | Back to the sale |
| Allow installs | What to allow in Android, in one sentence | Open Android's setting, Not now |
| Downloading | How far, in MB and as a bar. You can go on selling | Cancel |
| Downloaded | Ready to install | **Install** |
| Not updated | The app was not updated | **Install** |
| Failed | The reason; with too little room, how much is needed | Try again |

Needs help never says to remove the app. Server first has no other way on.
`Back to the sale` closes the page; on the lock it leads to the PIN.

## Banner and dot

- The banner is on top of Sell, only with verdict Ready, no sale open, and not within 24 hours of Later. It pushes the
  content down.
- The dot is on the account button and on App update as long as the verdict is Ready. A screen reader says `Update ready`.
- Nothing opens by itself.

## The yellow bar

`Update the app to send` opens App update, also where a tap did nothing before. Every other message of the bar opens Waiting
to send, as before.

## Accessibility

Targets of 48 dp; the text at 150 % and 200 % does not cut off a button; progress is spoken at each quarter, and each new
state once.
