# Contract: Attendant App

Looks as the app does today. Targets are at least 48 dp. The Queue follows [the mock-up](../mockups/queue.html).

## Selling

| When | The app |
|---|---|
| An item that asks for nothing is tapped | behaves as today |
| An item that asks for a photo is tapped | adds a new line and opens the camera, titled "Photo of Shoe cleaning" |
| It is a package | does so for each item in it that asks, one after the other, and says which |

**Camera**

| Control | When |
|---|---|
| Take | always; each photo shows small below, up to 5 |
| Done | with at least one photo |
| Skip | only for an optional photo without one yet; one tap |
| The camera does not work | only for a required photo without one yet; "Record without a photo? The owner sees this." |

Going back from a required photo keeps the line, which then says that it needs one. There is no way to the gallery.
When the camera is refused, missing or does not start, the screen says why, and offers the same way on.

**The line**

- Its photos show small below the name, with a button for one more until there are 5.
- Tapping one opens it large, with Take again and Remove.
- A line that still needs one says "Needs a photo" and opens the camera when tapped.
- The stepper raises the count and keeps the photos (R11).
- Removing the line or leaving the sale forgets the photos.

**Confirm**

| Missing | It says |
|---|---|
| A photo | "Shoe cleaning needs a photo", and leads to the line |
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

**Released** is the last group: orders released today, last first, each with when and by whom. Show earlier adds those of
the last 30 days, by day. It works without a connection. With none today it says "Nothing released today", and Show
earlier stays.

**Releasing early** says what is left: for laundry as today, and "Not finished yet: Shoe cleaning." for services. An
order without laundry never says "Not packed yet."

**The search** looks in both parts and in Released, whichever is chosen, and says in which part an order is.

## An order, and the sheet of a sale

- Photos are under the service they belong to. Tapping one opens it large; swiping goes to the next.
- Without a connection a large one that is not on this tablet shows small, with "Connect to see it larger".

| State | It says |
|---|---|
| Waiting, on this tablet | shows it |
| Waiting, on another | "Still on another tablet" |
| Missing | "Never arrived" |
| Erased | "Photos were erased" |
| Recorded without a required one | "No photo: the camera did not work", "No photo: the tablet was full" or "No photo: skipped" |

- The opened order says what is not ready. Start and Done are there too, and Not released on a released order.
- Photos have a text for screen readers: "Photo 1 of 2, Shoe cleaning".

## Kept on the tablet

Sending goes on in the background after the records, one at a time. Account shows how many photos still wait, together
with receipt photos. See [the data model](../data-model.md#on-the-tablet).
