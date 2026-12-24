# App UI Contract: Paying with a Method

Adds to [010's app-ui.md](../../010-attendant-android-pos/contracts/app-ui.md) and
[013's](../../013-offline-selling/contracts/app-ui.md); their colours, type, spacing and touch sizes hold.
Texts say what something means for the attendant, never what the owner did or must do.

## Sale sheet

- **Only cash in the shop**: no choice is shown.
- **Otherwise**: `Cash`, then the methods by name, two in a row, 56 dp high, names on at most two lines. From
  150 % font size one in a row.
- Cash works as today. Tapping a method opens **Pay with {method}**.
- With more than three methods, or large text, the foot scrolls and `Confirm` stays in place.
- When the list was never received: only cash, and one line `Other payment methods are not available yet.`

> **Changed by 014**: a sale with a wash or a dry also has `Pay later`, last, so there is a choice in a shop with
> only cash too. The same choice and the screen below take the payment of an order from the queue, with
> `Take ₱140.00` on the button: [014's app contract](../../014-laundry-queue/contracts/app-ui.md).

## Pay with {method} (full screen)

From top to bottom; the button stays in place at the bottom.

| Part | Content |
|---|---|
| Top bar | Back, `Pay with BPI` |
| Card, white | `{shop}`, `BPI`, the kind of the code, the code, the account name, the full name below it if there is one |
| Amount | `₱140.00` as a large figure under the code, inside the card |
| Below the card, code without amount | `The customer types ₱140.00.` |
| Below the card, code with amount | button `Code not accepted` |
| Reference, if the method asks for one | field `Reference number`, and button `Take photo` |
| Bottom | `Record ₱140.00` |

- The card is dark on white in every theme. Sizes as in research R9. The screen stays on while it shows.
- The kind is a light green tag (`#4ade80`): `InstaPay QR` for a personal code, `QR Ph` for a business code.
  These are words, not the official marks.
- **A number instead of a code**: the card shows the shop, the method, the number exactly as the owner typed it, and
  the amount. Number and amount have the same large figure. A long number breaks at its spaces or hyphens onto the
  next line, and one without them wherever the line is full; it is never cut or made smaller. No tag, no
  `Code not accepted`, and no `The customer types …`.
- When the method changes or is deleted while this screen is open, the screen stays as the customer saw it, and the
  sale is recorded with that.
- `Code not accepted` changes to the code without an amount and to the text for it, until the screen closes.
- Back returns to the sale with all items; nothing is recorded.
- If the comparison of research R8 fails, there is no code: `This code cannot be shown. Use another payment
  method.`
- Wide screens put the card left and the rest right. The code takes 70 % of the height, 320 to 440 dp, so that
  the amount stays in view.
- `Record` is enabled when the reference has its form or none is asked for. Spaces in it do not count. It never
  says that a payment arrived.
- A line that was removed from the sale cannot be brought back (`Undo`) once a method is chosen.
- A screen reader reads the card as one: `Code for ₱140.00, BPI, InstaPay QR, JUAN D.` With a number:
  `Send ₱140.00 to Maya, number 0917 555 0123.`

## Take photo

- Camera full screen with `Photograph the receipt on the customer's phone`, a shutter button, and Back.
- The camera permission is asked for at the first tap. Refused: `Type the number instead.` under the button,
  and typing works.
- After the shutter: `Reading…`, then **Check the number**.

## Check the number

| Case | Shown |
|---|---|
| One number | the photo, the number large, `Compare it with the customer's phone.` |
| Several | the photo, and each number with the words beside it, to pick one |
| None | the photo, `No number found.`, an empty field |
| Amount differs | warning `The receipt says ₱104.00. This sale is ₱140.00.` |

- The number can always be changed in its field. Buttons: `Use this number`, `Take again`.
- The photo can be enlarged with two fingers.
- Back on the payment screen: the number in the field and a small picture beside it. The amount warning stays
  there too. `Take again` replaces the photo until the sale is recorded, never after.
- No room for the photo: the number is used, with `The photo could not be saved.`

## Problems

| Case | Text |
|---|---|
| Number already used | `This reference is already on the ₱140.00 sale of 14:05.` under the field |
| Offline, number used in a sale kept on this tablet | the same |

## Shift and closing

- `GCash` rows become one row for each method used, by name, under cash. A method without sales has none.
- A sale's row says the method and its reference. A sale with a photo has `Photo`: tapping shows it while the
  shift is open. Offline, a photo that is still on the tablet is shown; else `Not available while offline.`
- Under the totals, only while photos wait: `2 photos not sent yet`. They do not count as records in the bar.
