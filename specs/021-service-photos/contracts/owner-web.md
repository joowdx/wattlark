# Contract: Owner's Pages

Every control is a shadcn component. Targets are at least 44 pixels, from 360 pixels wide.

## The item form (Prices)

Below the price, for washing, drying and service:

| Field | Control | Help text |
|---|---|---|
| Photo | three choices: Don't ask, Optional, Required | "The tablet asks for a photo when this is sold." |
| Name on the bag | the same | "One name is asked for the whole sale." |
| Track in Queue | switch, only for a service | "Each sale of it is followed in the Queue until it is released." |

- They start as FR-002 says. Changing the kind while adding sets them to that kind's start.
- After choosing Product or Package, the fields go and a line says "Nothing is asked for a product" or "A package asks
  for what its items ask for".
- Saved with `POST` and `PATCH` of the item: `asks_photo`, `asks_name`, `tracked`. Fields not sent stay as they are.
- Turning tracking off says "Orders already in the Queue stay until they are released."

## The price list

Small signs with words after the item's name: "Photo", "Photo (optional)", "Name", "Name (optional)", "Tracked".
Nothing for Don't ask. An optional name of a wash or dry is what every shop starts with, and it is shown too.

## The change history

"Shoe cleaning: photo from Don't ask to Required", and the same for the name. "Shoe cleaning: now tracked in the
Queue" or "no longer tracked in the Queue".

## The Counter

- An item that asks for a photo shows "Add photo" on its line, up to 5 on a line and 20 in a sale. It opens the
  computer's file window, or the camera on a phone.
- A required one that is missing says "This asks for a photo", with "Skip photo". Without either, the sale is not
  recorded.
- A second line of the same item can be made with "Add another".
- The name follows the strictest choice, as in the app.
- The chosen photo is shown from a `data:` address (research R9).
- Photos on an item that asks for none by the settings of now: "Shoe cleaning does not ask for a photo. Remove it." The
  sale stays open.

| Route | Does |
|---|---|
| `POST /shops/{shop}/smaller-photos` | takes one file `photo`, answers `200 image/jpeg` with the smaller one; keeps nothing |
| `POST` of the sale, now multipart | `photos[]`, with `lines[].photos` or `lines[].parts[].photos` as places in it; `skip_photo` on a line or part |

| Refused file | Words |
|---|---|
| over 10 MB, over 50 megapixels, or broken | those of the shop icon (020) |
| not a picture | "This kind of file cannot be used. Choose a JPEG, PNG, WebP or AVIF." |
| SVG | "Choose a photo. An SVG is a drawing." |

A refused file is named with its reason on the line. The rest of the sale stays as it was.

`skip_photo` is kept as `no_photo: skipped`. The time of a photo from a file is the time of the sale.

## The Queue

As [the app's](app-ui.md#the-queue), on the page of today:

- Laundry and Services are a choice above the groups, in the address as `?part=services`.
- Released today is in the page (`released_today`). Show earlier loads the 30 days that the search already uses.
- The page Released, by day, stays as it is.
- Start, Done and their undo use the route of the other steps, with `started` and `finished`.
- In the search a row says "Laundry", "Services" or both, and "Released" when it is.
- The page Not paid says under "Where it is" the stage of the only part, or both: "Drying. Services: to do".
- Releasing early says what is left: "Not done yet: Wash." and "Not packed yet." for laundry as today, and "Not finished
  yet: Shoe cleaning." for services. An order without laundry never says "Not packed yet."

## An order and a sale

- Each photo is small beside its line. Opening it shows it large, when it was taken, and its
  [state](../data-model.md#state-of-a-photo) in words. "Time not certain" is beside the time when it is beside that of
  the sale.
- The name on the bag is shown with the order, as today. A sale without an order shows it in the same place: "Name on
  the bag: Ana". The message after a sale at the Counter has it too. After 30 days it is gone.
- A line without a required photo has a sign: "No photo: camera did not work", "No photo: tablet was full" or "No photo:
  skipped". The list of sales has it too, so the owner need not open each sale.
- A sale whose photos were erased says "2 photos, erased on 24 January".
- There is no button to replace or remove one.
- A record that waits for the owner's decision says on each line "2 photos, not sent yet", "No photo, though one was
  required", or the sign of its reason, and "No name, though one was required". Its photos come after the decision.

| Route | Who |
|---|---|
| `GET /service-photos/{photo}` and `/small` | the owner of the shop. All others `404`, an attendant's web session too: attendants see them in the app, at [its own address](attendant-api.md) |

Sent with `Cache-Control: no-store`. The fingerprint is checked when the sale is opened, and not for lists.
