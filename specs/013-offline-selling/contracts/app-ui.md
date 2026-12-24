# App UI Contract: Offline and Lock

Adds to [010's app-ui.md](../../010-attendant-android-pos/contracts/app-ui.md); its colours, type,
spacing and touch sizes hold. Money and dates are written as there.

## The bar

One line, 32 dp high, above the bottom tabs. On a screen without tabs (sale, sheets with their own foot,
sign-in, lock) it is above the foot or at the bottom edge. The content gets that much shorter; nothing
is covered. Sheets show it at their bottom edge.

| State | Text | Colour |
|---|---|---|
| Offline, nothing waiting | `Offline` | sheet, white text |
| Offline, waiting | `Offline · 3 waiting to send` | sheet, white text |
| Sending | `Back online · sending 3` | highlight, text on highlight |
| Done | `Back online`, gone after 2 seconds | highlight |
| Server not recording | `The server is not recording · 3 waiting` | warning, `#121212` text |
| App too old | `Update the app to send · 3 waiting` | warning, `#121212` text |

- Shows and clears as in research R15. While records are asked for one at a time online, no bar shows.
- Each change of state is spoken once, politely. A new count is not spoken.
- Slides in 150 ms; with "remove animations" it appears.
- Tapping opens **Waiting to send**. On the lock and sign-in screens it cannot be tapped.

010's full screens for "cannot reach the server", "update needed" and "recording stopped" go away for an
enrolled tablet; enrolment still uses the first.

## Waiting to send (sheet)

- Heading `Waiting to send`, below it `Offline since 14:05. Everything is sent by itself.`
- One row per record, oldest first: what it is (`Sale`, `Void request`, `Shift opened`, `Shift closed`,
  `Stock in`, `Write-off`, `Count`), its time, its attendant, and its amount for sales of the signed-in
  attendant only.
- No button, no swipe, no long press on a row.
- Empty: `Nothing is waiting.`

## Changes on existing screens while offline

| Screen | Change |
|---|---|
| Sell | Under the search: `Prices from 14:05` (with the date if not today). Units on hand end in `· this tablet` |
| Machine choice (in the queue since 014) | No motion, no state colour. One line: `Machine states are not known while offline.` Every machine can be chosen |
| Sale, after Confirm | Spinner in the button for at most 3 seconds, then a message `Saved on this tablet`; online the message stays `Recorded` |
| Sale, a refusal | As in 010 |
| Shift | Waiting sales listed in order with `Waiting to send`; totals and expected cash include them. Under the totals: `Includes 3 not sent yet` |
| Open shift | Works. When another attendant's shift is known to be open: 010's text naming them |
| Close shift | Shows expected cash and difference, then `These can still change when everything is sent.` with one button `Sign out` |
| Void | `Void requested` at once; for a waiting sale, `Waiting to send · Void requested` |
| Stock | Saves with `Saved on this tablet`; units end in `· this tablet`, and a count made here is the last count at once |
| Storage full | Problem banner `Not saved. This tablet is full.` What was typed stays on the screen. The same for a sale, a shift, a void and stock |

The queue works offline too: what this tablet knows, with its own steps in it. Its marks are in
[014's app contract](../../014-laundry-queue/contracts/app-ui.md).

An uncertain time is written `about 14:20`.

## Signing in offline

| Case | Text |
|---|---|
| Known attendant, right password | signs in; asks for no new PIN |
| Wrong password | `Wrong username or password.` as online |
| Never signed in here | `The first sign-in on this tablet needs the server.` |
| Too many tries | `Too many tries. Try again in 60 seconds.`, counting down |
| Storage full | `This tablet is full. Make room, then sign in again.` No password is tried that cannot be counted |

## Choose a PIN

After a password sign-in when this attendant has none on this tablet, after "Use password", and from
"Change PIN" (which asks for the current one first).

1. `Choose a PIN`, `4 digits. It opens this tablet when it locks.`
2. `Type it again`. If it differs: `The two PINs are not the same.` and back to step 1.

A 3 × 4 key pad with keys of at least 64 dp, four dots, a delete key. Digits are never shown, and a
screen reader says `1 of 4 typed`, never the digit after it is typed. It cannot be skipped. "Change PIN"
begins with `Type your current PIN` and has `Cancel`. `This tablet is full. Make room, then try again.`
when it cannot be stored.

## Lock screen

- The attendant's initial and name, `Type your PIN`, the pad, `Use password`, `Someone else`, the bar.
- No sale, amount, unit or shift anywhere, also not in Android's list of recent apps while locked.
- The fourth digit checks at once. Wrong: the dots shake (or turn to the problem colour without motion)
  and `Wrong PIN. 3 tries left.`
- After 5 wrong: the pad is gone, `Too many wrong PINs. Type your password.`
- Right: the same screen as before, with everything typed.
- `Use password` asks for the password only, with `Unlock` and `Back to the PIN`.
- `Someone else` opens the sign-in screen with a way back. After the other attendant's password is
  accepted, and Jun had an unfinished sale: `Jun's sale is not recorded. Clear it?` with `Clear and sign
  in` and `Back`.

The account sheet gains `Lock` and `Change PIN` above `Sign out`.

## Signed out by the owner

The sign-in screen with the reason in 010's wording. When records wait, below it: `3 records are still
kept and will be sent.` A revoked tablet shows the enrolment screen with the same line, sending with its
old token first.
