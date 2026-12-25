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

A changed photo: "Photo added to Helmet cleaning 1 of order 253", "Photo of Helmet cleaning 1 of order 253 replaced" or
"Photo removed from Helmet cleaning 1 of order 253", with who, when and which device.

## The Counter

The look is screen 5 of [the mock-up](../mockups/items.html).

- The same item is one line with its stepper. Below it is a numbered row for each single item that asks for a photo, in
  a package under the item in it, as [in the app](app-ui.md#selling).
- Each row has its photos, and "Add photo" until there are 5. It opens the computer's file window, where several can be
  chosen, or the camera on a phone. A sale has no limit of its own.
- A photo opens large, with the others of that item below it, Replace and Remove photo.
- × on a row takes off that item, when there is more than one, and the message has Undo.
- A required one that is missing has "Skip photo" on its row, and then says "Photo skipped". Until then Confirm is off,
  with "Helmet cleaning 3 needs a photo".
- The name follows the strictest choice, as in the app.
- The chosen photo is shown from a `data:` address (research R9).
- Photos on an item that asks for none by the settings of now: "Shoe cleaning does not ask for a photo. Remove it." The
  sale stays open.

| Route | Does |
|---|---|
| `POST /shops/{shop}/photos` | takes one file `photo`, answers `200 image/jpeg` with the smaller one and its fingerprint in `ETag`; keeps it as a draft for 24 hours |
| `POST /shops/{shop}/sales`, a plain form without files | `lines[].photos[]` or `lines[].parts[].photos[]`, each with `piece` and `sha256`; `skip_photo` on a line or part when one of its items has none |

| Refused file | Words |
|---|---|
| over 10 MB, over 50 megapixels, or broken | those of the shop icon (020) |
| not a picture | "This kind of file cannot be used. Choose a JPEG, PNG, WebP or AVIF." |
| SVG | "Choose a photo. An SVG is a drawing." |

A refused file is named with its reason on the row. The rest of the sale stays as it was. A draft that is gone says
"Choose this photo again." on the row.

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

**The opened order**, screen 6 of [the mock-up](../mockups/items.html): the items have the same numbered rows. Until
[they are locked](../data-model.md#when-photos-can-change) each row has "Add photo", and the large view has Replace and
Remove photo. The words above Start, for the last photo of a required one and for a refused change are those of
[the app](app-ui.md#an-order-and-the-sheet-of-a-sale), with "Replace this one instead." for "Take it again to replace
this one."

| Route | Does |
|---|---|
| `POST /orders/{order}/photos` | one change: `line`, `part`, `piece`, `removes`, `adds` as [in the app's record](attendant-api.md#kind-photos-in-post-records), `adds` being the fingerprint of a draft, and `submit_key`, so that the same click sent twice is one change. Owner only, stopped while the history does not match, back to the page with the order as it is now |

The time of a photo added here is the time of the change. The large view of one that is refused closes, the row shows
the order as it is now, and the reason is on the row:

| Refused | It says |
|---|---|
| `photos_locked`, `photos_full` | as in [the app](app-ui.md#an-order-and-the-sheet-of-a-sale) |
| `photo_changed` | "This photo was already changed." |
| `photo_needed` | "This item needs a photo. Replace this one instead." |
| `photo_gone` | "Choose this photo again." |

## An order and a sale

The page of an order is screen 4 of [the mock-up](../mockups/items.html). The items of an order and of a sale under
Sales have the numbered rows of the Counter, to look at only.

- Each photo is small in the row of its single item. Opening it shows it large, when it was taken, and its
  [state](../data-model.md#state-of-a-photo) in words. "Time not certain" is beside the time when it is beside that of
  the sale.
- The name on the bag is shown with the order, as today. A sale without an order shows it in the same place: "Name on
  the bag: Ana". The message after a sale at the Counter has it too. After 30 days it is gone.
- A single item without a required photo has a sign: "No photo: camera did not work", "No photo: tablet was full" or "No
  photo: skipped". The list of sales has it too, so the owner need not open each sale. The
  sign goes when a photo is added to that item later.
- A sale whose photos were erased says "2 photos, erased on 24 January".
- There is no button to replace or remove one here; that is in the Queue.
- **Changed after the sale**, below the items, when there is a change: the last one first, each with the old picture
  (for an added one the new picture), "Photo added", "Photo replaced" or "Photo removed", the item "Helmet cleaning 1",
  who, on which device and when, and "Arrived later" as with the steps. The old picture opens large too.
  One made after the start, by [the steps known now](../data-model.md#when-photos-can-change), says "The work had already
  started."
- A record that waits for the owner's decision says on each line "2 photos, not sent yet", "No photo, though one was
  required", or the sign of its reason, and "No name, though one was required". Its photos come after the decision.
- A change of a photo that waits says "Photo added to Helmet cleaning 1 of order 253", or replaced or removed, with who
  and when, and why it waits: "The work had already started.", "This photo was already changed.", "This item already
  had 5 photos.", "It was the only photo of an item that needs one." or "The sale was voided." Accepting tries it again
  with the order as it is then. When the work has started, it says "Undo the start first, then accept."

| Route | Who |
|---|---|
| `GET /photos/{photo}` and `/small` | the owner of the shop. All others `404`, an attendant's web session too: attendants see them in the app, at [its own address](attendant-api.md) |

Sent with `Cache-Control: no-store`. The fingerprint is checked when the sale is opened, and not for lists.
