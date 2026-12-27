# Research: Queues of the owner's own, and the order of what is sold

## What is there now

- What an order is now is never stored. `services/order_replay` works it out from its sale and its steps
  (`queue_entries`), and `queue/OrderReplay.kt` does the same on the tablet. Both read `tests/fixtures/queue_orders.json`.
- That replay knows two parts, `laundry` and `services`. The stage of the order is the lowest of the two.
- `queue_entries` cannot be changed or deleted, and its `step` has a fixed list. A tracked service has `started` and
  `finished`. `released` is for the whole order. An undo names the last submission of a part.
- `tracked` is on the item and on what was sold: `sale_lines`, `sale_line_parts`, `sale_add_ons`.
- `order_states::in_queue` leaves out in SQL each order with a release, unless one was undone, so that old orders are not
  read again for ever. The replay decides about the rest.
- The kinds have a fixed place, `ItemKind::place()`. The web and the app each have a list of their own.
- The app asks how the shop stands every 3 seconds and reads the queue again when a revision changed. It has no such
  revision for the catalogue, which it reads when Sale opens.
- 024, 025 and 027 each raised the lowest app version. It is 13 now. The released 0.1.0 has version 9, so every tablet has
  to be updated for the next release in any case. An app that is too old goes on as without a connection: it sells and
  marks, keeps what it could not send, says `Update the app to send`, and sends it after the update.

## R1: Queues and steps are rows; Laundry is not one of them

**Decision**: Tables `queues` and `queue_steps`. Only the first step and the owner's own are rows; Ready and Released are
in the code. The queue that a shop starts with has the id of the shop, and so has its step In progress.

**Rationale**: Laundry, Ready and Released cannot be changed, so a row for them would only be something to guard. With
the shop's id, everything recorded before finds its queue and step without a mark, a query or a change of old rows (R4).

**Alternatives considered**: a row for Laundry with a flag (each query then has to leave it out); steps as a JSON list on
the queue (a removed step and its order could not be pointed at); a column that marks the first queue (one more thing that
could be wrong).

## R2: A mark says from which step to which

**Decision**: `queue_entries` gets nullable columns: the queue, the step it comes from, the step it goes to, and the name
of that step at the time. `started` goes to a step of the owner, `finished` goes to Ready. No new kind of step.

A mark moves only those of its things that are at the step it comes from (R6). So one that two tablets make counts once, as
today.

**Rationale**: The mark holds all that is needed to read it later, whatever the owner changes. The list of kinds of
`queue_entries` stays, so the table need not be made again.

**Alternatives considered**: only the step it goes to (a late mark could move an order back or ahead); the number of the
step (wrong after a move); every version of the steps with its time (much more to store and to replay, on two sides).

## R3: A removed step leads to the one before it

**Decision**: A removed step keeps its row, with the time and the step that was before it. An order standing there is
shown at that step, followed further if that one was removed too. The replay looks at each mark with the steps as they
were at the time of the mark, and at the end with those of now.

**Rationale**: No order is written to when the owner saves, so nothing can be lost and the history stays. The same change
can never alter how earlier marks were read, so no order can move ahead by it (FR-013). A mark made offline on a removed
step puts the order at the nearest step before it, as the spec asks.

**Alternatives considered**: writing a mark for each order when a step is removed (marks that nobody made, in the name of
nobody).

## R4: `tracked` stays, and the queue comes beside it

**Decision**: A nullable `queue_id` on `catalogue_items`, `sale_lines`, `sale_line_parts` and `sale_add_ons`. Tracked
without a queue means the first queue of the shop. Not tracked means none. Everything new is saved with its queue.

**Rationale**: What was sold cannot be rewritten. The rule is the same for an old sale, an item nobody saved since, and a
sale that waited on an old app. The update changes no row, so the history still agrees with them. The triggers on `tracked`
stay as they are.

**Alternatives considered**: filling the column in the update (against append-only, and the check of the history would find
rows that differ); taking `tracked` away (six tables and their triggers made again for nothing).

## R5: The replay has a part for each queue

**Decision**: `OrderNow.services` becomes a list with one part for each queue of the order. A part has its things, each with
its step, since when, by whom, and whether it is out. The laundry part stays, with one stage for all loads. The order's
stage stays the lowest of all parts. The server and the app change together, with the same examples.

- An add-on that is added to an item at Ready puts that item back to the step it was in before Ready, as today to In
  progress. What came to Ready with it by a mark from before the update goes back with it, as it did then.
- Photos can be changed while their own item is at the first step.
- An item with an add-on of another queue is a thing in both, with a step in each.

**Alternatives considered**: storing the step on the order (a second truth beside the marks, wrong when a late mark comes);
a step for each load (the machines already say where each load is, and Laundry stays as it is).

## R6: A mark says which things it takes

**Decision**: A new table with a row for each thing of a mark: a wash or a dry by number, or a single item by line, part and
piece. `released`, `started` and `finished` have them, and an `undo` that is only for some. One tap is one mark, also for
several things.

Steps:

- A mark moves those of its things that are at the step it comes from. When none is, it has no effect.
- A step from before the update has no rows and moves all of its queue. So old orders are read as they were (SC-003).
- An `undo` with things takes back only those; without, the whole mark. Each thing goes back only when that mark is its last
  step.

Releases:

- Every new release has its rows, also one of everything and one sent in the old form. Only those from before the update
  have none, and mean the whole order.
- Things that are already out are left away. When none is left, the release has no effect.
- An undo may name any release that stands, and brings back all its things and no others.
- A load is kept as its washes and dries, not as a load number.

**Rationale**: "Everything left" said without rows would mean something else once an earlier release is undone: shoe 1 would
stay out, although nobody released it any more. The pairs of washes and dries can change when something is added to the
order; the washes and dries themselves cannot.

**Alternatives considered**: one mark for each thing (undo of a release would be many undos, and one tap many marks that
could be sent apart); all things of a queue together (the shop does shoes one by one); a setting of each queue, one by one
or together (one more thing to understand, and wrong for the order that is the other way); a list in JSON on the mark (no
reference to the sale, nothing for the database to guard).

## R7: What a release does to the rest

**Decision**:

- *Queue*: its other things stay at their steps. The queue is Released when its last thing is.
- *Laundry*: a released wash or dry that waited is not done, with the reason. One in a machine comes out. The stage is
  worked out from the loads that are left.
- *Reason*: only when a ticked thing is not ready: a single item that is not at Ready in each queue it is in, or a
  load while Laundry is not at Ready.
- *An add-on of another queue* goes with its item, and counts in its own queue too.
- *Undo*: each thing comes back to the step it was in.
- *Not paid*: any release asks for the whole payment first; the rule for the owner stays.
- *Released for good*: the time of the release that took the last thing. Photos, name and search count from it.

**Rationale**: Each shoe has its own step, so what is ready can go without a word about the others.

**Alternatives considered**: a load that counts as ready when it is
dry (then giving one load early would ask nothing, and giving both would ask why they are not folded).

## R8: Leaving old orders out of the query

**Decision**: The mark `released` has a column `leaves_some`: 1 when something of the order was still in the shop when the
server stored it. `in_queue` leaves an order out only for a release with 0. An order with an undone release is read, as
today, and the replay decides.

**Rationale**: Old rows get 0, which is right for them. The query stays as fast as today.

**Alternatives considered**: counting things in SQL (the replay written a second time); reading every partly released
order's things (slower with each year).

## R9: The app must be updated

**Decision**: The lowest app version becomes the one that has this, as with 024, 025 and 027. What an old app kept is
understood after its update: a sale with `tracked` and no queue, `started` and `finished` without steps or things,
`released` without things (R1, R4, R6). The spec said that an old app goes on with all queues shown as Services; it now says
that it asks for the update.

**Rationale**: Every tablet has to be updated for the next release anyway. A second view of the queue for old apps would
have to be made, tested and kept, for nobody.

**Alternatives considered**: the old view (as above).

## R10: The order of kinds is one column of the shop

**Decision**: `shops.kind_order`, the five kinds in order. Empty means the order of today. The server sorts the items by it
and sends it with the catalogue; the web and the app draw their buttons from what is sent.

**Alternatives considered**: a table with a place for each kind (five rows that are only ever saved together); an order for
each tablet (the owner asked for one).

## R11: The tablets hear of a change

**Decision**: How the shop stands gets `setup_revision`: the number of entries that the shop's own settings have in the
change history (R13). When it differs from the one the app has, the app reads the catalogue again. The bag and the chosen
button stay. A price-list change that puts a service in a queue, or takes the last one out, changes `queue_revision`, so the
Queue is read again and `has_services` says which tabs there are.

**Rationale**: The history is always written with the change, it only grows, and it is right after a restart. The app asks
every 3 seconds, so a minute (SC-007) is easily met.

**Alternatives considered**: a counter in memory like that of the queue (each new change would have to remember to tell it);
reading the catalogue every minute (much more traffic for something that seldom changes).

## R12: One new migration, nothing made again

**Decision**: One migration makes three tables, gives each shop its first queue with its two steps, and adds nullable
columns, and `leaves_some` with 0. In the history, new fields are written only when they have a value.

**Rationale**: SQLite adds such columns with their checks and references in place; tried with SQLite 3.54. No row is copied
and none gets another meaning. Old entries of the history still agree with their rows, because an empty new field is not in
them.

## R13: Queues are in the history as settings of the shop

**Decision**: A change of a queue, its steps or the order of kinds is an entry of the shop (`shop`, `update`) that holds the
whole queue, or the whole order, as it is after the change. The history shows it in words, with what it was before.

The first queue of a shop is not a change that somebody made, so it has no entry. The check of the history accepts it as it
was made; after its first change it must agree with the last entry, as every other queue.

**Rationale**: `audit_log` has a fixed list of what an entry can be about, and that list is in 0.1.0. To add one, the most
protected table of the shop would have to be made again. Variants (025) and packs (027) are kept in the same way, as
entries of their item.

**Alternatives considered**: a new kind of entry (above); an entry for each shop's first queue (an update never writes to
the history today).
