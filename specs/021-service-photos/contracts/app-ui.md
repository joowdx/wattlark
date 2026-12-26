# Contract: Attendant App

Looks as the app does today. Targets are at least 48 dp. The Queue follows [its
mock-up](../mockups/queue.html), and items with photos follow [theirs](../mockups/items.html).

## Selling

| When | The app |
|---|---|
| An item that asks for nothing is tapped | behaves as today |
| An item that asks for a photo is tapped, or + on its line | counts one more on the one line of that item, and opens the camera for the new one, titled "Shoe cleaning 2", or "Shoe cleaning" when it is the only one |
| It is a package | does so for each single item in it that asks, one after the other, titled "Helmet cleaning 2, Rider set" |

**Camera**

| Control | When |
|---|---|
| Take | always; each photo shows small below, up to 5 |
| Done | with at least one photo; it says Next while another item of the package follows |
| Skip | only for an optional photo without one yet; one tap |
| The camera does not work | only for a required photo without one yet; "Record without a photo? The owner sees this." |

Going back from a required photo keeps the item, which then says that it needs one. There is no way to the gallery.
When the camera is refused, missing or does not start, the screen says why, and offers the same way on.

**The numbered items** ([R21](../research.md))

- The line shows name, count and price as today. Below it is one row for each single item that asked for a photo or has
  one: its number, its photos small, and a camera button until there are 5. With only one item there is no number.
- In a package the rows are under the item in it, at the indent of the items of a package. The numbers go on over all
  packages of the line: Rider set × 2 with two helmets each has 1 to 4.
- A row is one line of photos. What does not fit is counted on the last one: "+2".
- Tapping a photo opens it large, titled "Helmet cleaning 1", with the small ones of that item below, "Photo 2 of 5",
  Take again and Remove.
- An item without a photo has the button "Take a photo".
- × on a row takes off that item, when the line has more than one; an item in a package has no ×. − on the line takes
  off the last one. The message "Helmet cleaning 2 removed" has Undo, which brings it back with its photos.
- Removing the line or leaving the sale forgets the photos.

The same rows, without × and stepper, are in the opened order and in the sheet of a sale under Shift.

**Confirm**

| Missing | It says |
|---|---|
| A photo | "Helmet cleaning 3 needs a photo", or "Helmet cleaning 4, Rider set needs a photo", and leads to the row |
| A name | "Type the name on the bag", at the name |

With both missing, the photo comes first. The name is hidden, "Name on the bag (optional)" or "Name on the bag", by
the strictest choice. When the tablet is out of space, the sale is recorded and the app says "Recorded without its
photos. The tablet is full."

## The Queue

**Laundry | Services**: a choice below the title, each with its number of orders not released. Shown when the shop
tracks a service or an order with one is in the lists. It stays as chosen until the app is closed, and starts on
Laundry. The number on the Queue tab counts an order once.

| Laundry | Services |
|---|---|
| the groups of today | To do, In progress, Ready |
| Released | Released |

Empty groups are left out, as today. Within a group, the order is that of 014.

**A row** has the first photo, or the picture of the item, then number, name, what was sold and since when. In an order
with both, a line says how the other part stands: "Shoe cleaning · To do" under Laundry, and "Laundry is not ready yet"
or "Laundry is ready" under Services.

**The button of a row under Services**

| Stage | Button | Then |
|---|---|---|
| To do | Start | In progress |
| In progress | Done | Ready |
| Ready, and the laundry too | Release | the release of 014, with the payment when unpaid |
| Ready, laundry not | Release now | the same, with a reason |

A step is done at once, and the message that says so has Undo. The opened order has it too.

**Released** is the last group: orders released today, last first, each with when and by whom. Show earlier adds those
of the last 30 days, by day. It works without a connection. With none today it says "Nothing released today", and Show
earlier stays.

**Releasing early** says what is left: for laundry as today, and "Not finished yet: Shoe cleaning." for services. An
order without laundry never says "Not packed yet."

**The search** looks in both parts and in Released, whichever is chosen, and says in which part an order is.

## An order, and the sheet of a sale

- Photos are in the row of the single item they belong to. Tapping one opens it large; swiping goes to the next of that
  item.
- Without a connection a large one that is not on this tablet shows small, with "Connect to see it larger".

| State | It says |
|---|---|
| Waiting, on this tablet | shows it |
| Waiting, on another | "Still on another tablet" |
| Missing | "Never arrived" |
| Erased | "Photos were erased" |
| Recorded without a required one | "No photo: the camera did not work", "No photo: the tablet was full" or "No photo: skipped", until a photo is added to that item |

- The opened order says what is not ready. Start and Done are there too, and Not released on a released order.
- Photos have a text for screen readers: "Photo 1 of 2, Helmet cleaning 1".
- The items scroll and the button of the next step stays at the bottom.

**Changing photos in the opened order** ([when](../data-model.md#when-photos-can-change))

| While | It shows |
|---|---|
| Open | the camera button on each item with fewer than 5, and Take again and Remove in the large view. Above Start: "Up to 5 photos each. They can be changed until you press Start." For laundry: "[…] until the first load is in a machine." |
| The only photo of a required one | Remove is off, with "This item needs a photo. Take it again to replace this one." |
| Locked | the photos only, and once after Start "Started. The photos can no longer be changed." |

- Take adds the photo when Done is tapped, each as one change. The new photo shows at once, also without a connection.
- An order with a tracked service and a wash has the text of the parts that are still open.
- A change the server refuses is taken back on the tablet, with the reason:

| Refused | It says |
|---|---|
| `photos_locked` | "The photos can no longer be changed. The work has started." |
| `photo_changed` | "This photo was changed on another device." |
| `photos_full` | "This item already has 5 photos." |
| `photo_needed` | "This item needs a photo. Take it again to replace this one." |

- A change made without a connection that the server holds is taken back on the tablet too, with "The owner decides about
  this change." on the item, until the owner has decided.

- The sheet of a sale under Shift only shows photos. "Changed after the sale" is only on the owner's pages.

## Kept on the tablet

Sending goes on in the background after the records, one at a time. Account shows how many photos still wait, together
with receipt photos. See [the data model](../data-model.md#on-the-tablet).
