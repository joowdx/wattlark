# Contract: Owner Web

Follows the look of 011 ([web-ui.md](../../011-owner-web-look/contracts/web-ui.md)). Owner only.

## Routes

| Route | Handler | Notes |
|---|---|---|
| `GET /shops/{shop}/payment-methods` | `payment_methods::index` | page `PaymentMethods/Index` |
| `POST /shops/{shop}/payment-methods` | `payment_methods::store` | `name`, `asks_reference`, and either `number` or `content` with `full_name?` |
| `PATCH /payment-methods/{payment_method}` | `payment_methods::update` | any of `name`, `active`, `asks_reference`, `full_name` (with a code), `number` (without one) |
| `DELETE /payment-methods/{payment_method}` | `payment_methods::destroy` | only while not used (research R17) |
| `POST /shops/{shop}/payment-code-readings` | `payment_code_readings::store` | multipart `picture`, `method_id?`; stores nothing |
| `GET /payment-methods/{payment_method}/code` | `payment_method_codes::show` | SVG; `amount_minor?`, `version?` |
| `PUT /payment-methods/{payment_method}/code` | `payment_method_codes::update` | `content`, `full_name?`, `other_account` (bool) |
| `GET /payment-methods/{payment_method}/code-trial` | `code_trials::show` | SVG with ₱1.00 |
| `POST /payment-methods/{payment_method}/code-trial` | `code_trials::store` | `code_id`, `worked` (bool) |
| `GET /payment-methods/{payment_method}/sales` | `method_sales::index` | `shift?`, or `day?` with `owner?` (sales without a shift), or `from?`, `to?`, `attendant?`; page `PaymentMethods/Sales` |
| `GET /sales/{sale}/receipt-photo` | `receipt_photos::show` | JPEG, `no-store` |

- All writes except the reading are behind the history check. A shop, method or sale that does not exist is
  `404`; an attendant is refused as on every owner page.
- `GET …/code` with `amount_minor` puts the amount in only when the code takes one; otherwise it answers the
  plain code. A method without a code is `404`. `version` is the one on the page that asks, so an older page
  shows the code of the account it names; without it the current code is drawn.
- The page sends back the `content` that the reading gave. The server reads and checks it again.

- The reading answers the flash `reading`: `content`, `kind` (`personal`, `business`), `bank` (`id`, `name`,
  null when unknown), `account_end`, `account_name`, `other_account`. After a method got a code, the flash
  `try_code` holds the method's id, and the page opens the trial.
- After `DELETE` every address of the method answers `404`, except its sales and `…/code` with a `version`: a
  Counter page from before the deleting can finish its sale. Once that page is renewed it no longer offers the
  method, as with one that is turned off, and the owner picks another.
- A method in the list has `number` (null when it has a code), `can_delete`, and `code`: null, or `id`, `kind`,
  `bank`, `account_name`, `account_end`, `full_name`, `takes_amount` (null when not tried) and `tried_ms`.

| Refusal | Field | Text |
|---|---|---|
| `bad_picture` | `picture` | Use a PNG, JPEG or WebP picture of at most 8 MB. |
| `unreadable` | `picture` | No QR code could be read from this picture. |
| `two_codes` | `picture` | This picture has more than one QR code. Use a picture with one. |
| `not_payment_code` | `picture` | This is not a payment code. If it is an old GCash or Maya code, get the newer one from the app. |
| `damaged` | `picture` | This code is damaged or was changed: its check digits do not match. |
| `not_philippine` | `picture` | This payment code is not for the Philippines and pesos. |
| `unknown_kind` | `picture` | This code is neither a personal (InstaPay) nor a business (QR Ph) code. |
| `no_account` | `picture` | This code does not name a bank and an account. |
| `one_payment` | `picture` | This code is for one payment. Use the account's reusable code, without an amount. |
| `account_taken` | `picture` | This account is already used by {method}. |
| `name_taken` | `name` | {name} is already in the list. |
| `bad_number` | `number` | Use 4 to 30 digits, at most 60 characters in all. Spaces, hyphens and a + in front are fine. |
| `method_used` | `payment_method` | {method} has been used, so it cannot be deleted. Turn it off instead. |
| `other_account` | `content` | This code belongs to another account. Confirm the change. |
| `code_replaced` | `worked` | The code was replaced meanwhile. Try the new one. |

A `content` that fails gets the same texts on `content`. An empty name, and an empty number without a `content`, are
usual field errors on `name` and `number`; so is a `number` sent for a method with a code. What was typed stays in
the form after any refusal. After `method_used` the list is loaded again, so `Delete` is gone and `Turn off` is
there.

## Payments (`PaymentMethods/Index`)

In the shop's menu after Prices.

- **List**: Cash first, without buttons. Then methods by name, turned-off ones last and marked `Off`. Each has
  the name, `Personal` or `Business`, bank, account name, `ends in 4821`, and one of `Amount is in the code`,
  `Not tried yet`, `Amount is typed by the customer`. Without a code: the number.
- **Add**: two ways, `From a QR code` and `Name and number`.
- **Name and number**: both required. Under the number: `This number is not checked with any bank. Compare it with
  your account.`
- **After reading**: bank name or `Bank code XXXXPHMMXXX`, account name, end of the account, personal or
  business, and the name to use: filled in when the bank is known, else empty and required. Full name:
  optional, required when the code has no name. Below: `These checks do not prove that the account is yours.
  Check the details.` For a personal code also: `Banks keep personal and business accounts apart and may ask a
  shop for a business code.` Buttons `Add` and `Cancel`.
- **Try the code**: opens after adding and from the list. The code for ₱1.00 and `Scan this with an app of
  another account. Does it show ₱1.00 and your name? You do not need to pay.` Answers `Yes, it shows ₱1.00`,
  `No`, `Later`. The last answer stays visible with its date.
- **Change**: name, reference number on or off, number or full name, `Turn off` or `Turn on`, `New code` or, for a
  method with a number, `Add a code`. The number has the same text under it as when adding. A new code of
  another account shows both accounts side by side and `Change the account`.
- **Delete**: only on a method with `can_delete`, turned off or not. It asks `Delete {method}?` with `It was never
  used. This cannot be undone.` and the buttons `Delete` and `Cancel` (shadcn alert dialog). Then `{method} deleted.`

## Counter

- The payment choice lists cash and the methods, as in the app; with only cash there is no choice.
- A method with a code shows the same card: shop, method, kind, code, account name, amount, `Code not
  accepted`, and the text for a code without an amount. The page asks the server for the code of the total
  shown.
- A method with a number shows the card with shop, method, the number and the amount, both large. A long number
  breaks as in the app ([app-ui.md](app-ui.md) "Pay with {method}"). No code, no tag.
- The reference number is typed. No photos.
- **Changed by 014**: `Pay later` for a sale with a wash or a dry, and the same payment choice for an order in the
  queue: [014's web contract](../../014-laundry-queue/contracts/owner-web.md).

## Shifts, days without a shift, periods

- **Changed by 014**: the figures and lists below count the payments taken, also those for orders of an earlier shift.
- `GCash` becomes one figure for each method used. Each opens its list of sales for that shift or period.
- **Method sales**: time, amount, reference, attendant, account (bank and end, or the number the customer was
  shown), photo; and the total, which is the figure that was tapped. Voided sales are left out.

## A sale

| Mark | When |
|---|---|
| `Typed` | the number was typed |
| `Corrected, read {number}` | changed by hand after reading |
| `Receipt says ₱104.00` | the amount read is not the total |
| `Photo` | opens the photo |
| `Photo not arrived yet`, `Photo missing`, `Photo erased after 90 days` | instead of it |
| `Made with old details` | research R6 |
| `Made with a deleted method` | research R16; instead of the one above |

Lists show `Typed`, `Photo`, the mark about the method, and the amount mark. A held sale shows its method, its
number and the same marks; its reason `reference_used` reads `This reference is already on another sale`.
