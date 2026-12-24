# Research: Laundry Queue

Read on 2026-12-24: the code of this branch (015 up to its phase 5) and of `master` (save fixes `c14abaf`,
specs 011 and 016). No outside technology is needed, so the findings are about our own code.

## Findings

- **US7 is built.** `b241000` lists washes, dries, products, services on Sell and on the Counter
  (`CatalogueItem::on_sale`), with `tests/f014_sell_order.rs`. FR-026 needs nothing more.
- **A machine is tied to the sale in ten server files**, all through `sale_lines.machine_id`. The owner's
  check reads it in one place, `models/reconciliation/activity.rs::lines`. The rule that places a cycle in a
  shift (`scope.rs`, with its grace time) already works on a bare time, so a run can use it as it is.
- **Money is added up sale by sale** in `shift_totals`, `method_totals`, `sales_periods` and the list of a
  method's sales. The number check for references looks only at sales, and a receipt's photo is keyed by sale.
- **Every record from a tablet is kept whole.** `phone_records.payload` is append-only, and a held record's
  payload is copied into the change history. A customer's name inside it could never be erased.
- **The tabs exist only in an open shift.** `HomeScreen` shows the opening form alone when there is none, but
  FR-014 lets attendants work the queue without one.
- **A tablet asks `/contact` every 3 seconds** and re-reads its payment methods when their revision differs.
  The web's live feed carries news of plugs only.
- **Machine states are worked out, never stored** (009), from cycles with their start and end.

# Decisions

## R1. Runs are not stored

**Decision**: An order is one row for one sale. Its runs are named by kind and number: washes 1 to n and dries
1 to m, counted through the sale's lines in line order. No table of runs.

**Rationale**: The sale already says how many were sold and never changes, so a copy could only disagree with
it. "One run per unit" (FR-002) then holds by construction. A tablet can name a run offline before the server
has given anything an id.

**Alternatives considered**: One row per run: gives a foreign key, but adds a second record of what was sold
and ids that an offline tablet does not have.

## R2. Steps are entries, and the stage is worked out

**Decision**: One append-only table, `queue_entries`. Steps: `put_in`, `move` (another machine for the same
run), `take_out`, `still_in`, `not_done`, `packed`, `released`, `named`, `undo`. One pure function replays an
order's entries in the order they were made and gives each run's state, the stage and the time in it. Nothing
worked out is stored.

| Run is | After |
|---|---|
| waiting | the start |
| in a machine | `put_in`, `move` |
| out | `take_out`; for a wash, the next dry; `packed` |
| not done | `not_done`; an early `released` for every run still waiting |

| Stage, first that fits | When |
|---|---|
| Released | a standing `released` |
| Ready | a standing `packed` |
| To wash | a wash is waiting |
| Washing | a wash is in a machine |
| To dry | a dry is waiting |
| Drying | a dry is in a machine |
| To fold and pack | otherwise |

**Rationale**: FR-007 defines the stage as the earliest with something to do, which is exactly this list.
Replaying in the order made gives the same result however late a tablet sends (SC-007).

**Alternatives considered**: A stage column: would need updates, repair after late steps, and could disagree
with the entries.

## R3. Which wash a dry follows

**Decision**: Dry n follows wash n. The last dry also follows every wash with a higher number. Putting a dry in
takes the washes it follows out of their machines. The screens call a wash and its dry a **load**.

**Rationale**: FR-009 wants no separate tap. With one wash and one dry this is the plain case. With several it
needs no extra question, because the attendant picks the load. Two washes dried together in one bought dry
come out together.

**Alternatives considered**: Asking which washer the clothes came from: one more tap each time, and the answer
changes nothing in the check, which counts each run in its own machine.

## R4. Corrections

**Decision**: Two ways, both new entries.

- `move` changes the machine of a run that was put in. The run keeps the time it was **first** put in (AS4-6).
- `undo` takes back the order's last standing submission: a wrong order put in, Packed or Not done tapped by
  mistake, or a release. For a release a reason is required, and the order returns to the stage it was in
  (AS3-5), because the replay simply leaves the release out.

What the submission did to another order (R6) is not taken back with it.

**Rationale**: The spec names a wrong machine and a wrong release. A wrong order or a wrong Packed is as likely,
and one general step covers all of them. Only the last one can be undone, so no later step loses its ground.

**Alternatives considered**: One correcting step for each kind of mistake: more steps, each with its own rule.

## R5. When a machine stops showing an order (FR-012)

**Decision**: Worked out from the counted cycles when the queue is read. The first cycle that had not ended
when the run was put in is taken as the machine's work on it. A later cycle means that the machine started
again: it no longer shows the order, and the order asks `Taken out` or `Still in it`. `still_in` starts the
same rule again from that moment. The order's stage does not change (FR-011).

**Rationale**: Nothing is written because of a plug, and nothing depends on how long a cycle ran. It is used
only for what is shown; no run is paired with a cycle in the check (FR-025).

**Limit**: A run marked only after its cycle had ended keeps the machine through the next cycle. Then the queue
shows one order too long; the check is not touched.

**Alternatives considered**: Taking the order out by itself: FR-011 forbids it.

## R6. A machine that holds another order (FR-010)

**Decision**: The device asks: `They were taken out`, `Both are in it`, or back. The answer goes with the step as
`others`: `taken_out` or `together`. For `taken_out` the server writes a `take_out` for the other order in the
same save. Online, a step without an answer into a machine that holds another order is refused as
`machine_taken` with the order's number. A step that waited on a tablet is stored without it, and both orders
show the machine.

**Rationale**: The second answer is the edge case of a shared dryer. An offline tablet cannot know of an order
put in by another tablet, and its step already happened.

## R7. Two devices, the same order

**Decision**:

- **Online**: a step names the last entry its device showed for the order. If the order has moved on, the step is
  refused as `order_changed`, with the order as it is now.
- **After waiting**: the step is stored, never refused for the stage. The replay gives no effect to a step that
  no longer fits: a run put in twice counts once by the first made, and a second release changes nothing. Such
  an entry is marked `Had no effect` on the order, and the order is in the owner's list `To check`.
- **Held** (013) only when it cannot be stored at all: unknown order, machine or run, or R14's unpaid release.

**Rationale**: 013 keeps what happened. Being first by the time made gives the same result in either order of
arrival (AS6-4, SC-007).

**Alternatives considered**: Holding every step that does not fit: the owner would have to decide about steps
that need no decision.

## R8. Numbers that two offline tablets never share

**Decision**: Numbers go from 1 to 9999 and round again. Every number given is a row in `order_numbers`, with
the tablet it was given to, or none for the web. A tablet keeps 200 unused ones and asks for more when fewer
than 150 are left. Giving takes the next numbers after the last one given and skips those in use: by an order
that is unreleased or left the queue in the last 30 days, or kept unused by a tablet that is not revoked for
30 days. A sale names one of its tablet's numbers; the server checks that it was given to it and is unused.

**Rationale**: The number written on the bag offline is final (AS6-3). At 50 orders a day a round takes over
half a year. 200 numbers cover several full days without a connection.

**Limit**: A tablet that used all 200 without any contact cannot sell a wash or a dry until it is connected; it
says so. Products and services still sell.

**Alternatives considered**: A letter for each tablet ("A27"): never runs out, but the letter must be written
and said each time, "27" would find two orders, and a tablet set up again would start over. Numbers given on
arrival: the bag would carry a different one.

## R9. The customer's name

**Decision**: The name is kept apart from everything append-only, in two small tables whose rows can be deleted:
`order_names`, and `held_names` for a held sale. In a tablet's record the name is a field beside `data`, and the
server takes it off before it keeps the payload. The history says that a name was set or changed, by whom and
when, never which. A daily task deletes it 30 days after the order was released and paid, or left the queue by a
void. A held name is deleted with the owner's decision, at the latest 30 days after it arrived.

When two devices set a name, the one made last stays.

**Rationale**: FR-020 and SC-008. Whatever goes into `phone_records` or the history can never leave it, so the
name must not get there first.

**Alternatives considered**: Encrypting names and destroying the key: more parts for the same result. A name
column on `orders`: an order row could then not be append-only.

## R10. A sale paid later

**Decision**: `sales.payment` gains `later`; the row is written once like any sale. Taking the money writes a
row in `later_payments` with the same payment fields as a sale (015). Undoing it is a request and a decision,
built like a void's.

One service, `money_taken`, answers "which money was taken, when, by whom, in which shift" from sales paid at
once and from later payments. Shift totals, method totals, periods, the list of a method's sales and the
history's money check use it instead of the sale. The check that a reference is not used twice, and receipts'
photos, cover both.

**Rationale**: FR-030 and FR-032 want the sale untouched and the payment as its own entry. One source for money
keeps every total agreeing (SC-009).

**Alternatives considered**: A payment row for every sale: more even, but it rewrites all that 015 just built
for sales, for no visible gain.

## R11. Two payments for one order (AS8-12)

**Decision**: Both are stored. The one **made first** that is not undone pays the order. Another one is a
**double**: it counts in no total and is in the owner's list `To check` until they undo one of the two. Undoing
the first makes the other one count. Online a second payment is refused as `already_paid`.

**Rationale**: The spec says that the first one made pays. When the later one arrives first it is already
stored and cannot be taken back into the held list, so "held" must be something worked out. This gives the same
totals in either order of arrival. When a closed shift is touched it gets an adjustment, as 013 does for a late
sale.

**Alternatives considered**: Holding whichever arrives second: simpler, but the result would depend on which
tablet found the network first.

## R12. Figures of a shift

**Decision**: Expected cash and method totals count the money taken in the shift. Two lists are added: its sales
not paid when it closed, and payments it took for earlier sales. What a closing stored stays; later changes are
adjustments, as today. "Not paid when it closed" is judged by what the server had at the closing, so it does not
change afterwards. Item totals stay by the sale's time and gain the part not paid now.

**Rationale**: FR-033, FR-034.

## R13. The owner's check

**Decision**: `activity::lines` becomes `runs`: each run with its machine, the time first put in, whether it is
paid and whether its sale is voided. The shift is chosen by that time with the cycle rule. The verdicts stay. Two
facts are added:

- to a machine's row: how many of its runs are not paid, and, when more was counted than sold while runs of its
  kind were waiting **at the end of the period**, `A sold load may have been started without being marked`;
- to the page: washes and dries sold and waiting at the end of the period, and runs not done in it, with reasons.

**Rationale**: Every run waits for some minutes, so "were waiting" can only mean still unmarked at the end. Else
the sentence would show each time and say nothing.

**Alternatives considered**: A new verdict: the machine still disagrees by the same number, so it is the same
verdict with a hint.

## R14. Release and money

**Decision**: An attendant's release of an unpaid order is refused as `not_paid`. The app then opens the payment
and sends two records after one tap, `payment` and then `queue`. On the web one request does both in one save. A
release that waited on a tablet and finds the order unpaid is **held** for the owner, whose word it needs
(FR-016).

**Rationale**: The money is recorded even when the release behind it fails, never the other way round.

**Alternatives considered**: One record for both: a payment that is right would be held or refused because of the
release.

## R15. Voided orders

**Decision**: An order with an approved void is in the queue only while a `put_in` or `packed` stands in its
replay, and until it is released. It is marked `Voided`, keeps its stage, and needs no payment. One that was never
put in leaves at the approval. A `put_in` that arrives later from an offline tablet brings it back, whether it was
made before or after the approval.

**Rationale**: Decided by the user on 2026-12-24. Clothes that were in a machine are in the shop until someone hands
them over, also when they wait between two machines.

**Alternatives considered**: Keeping it only while a run is in a machine or packed: wet clothes that wait for a dryer
would drop off the list.

FR-037 widens who may ask: an attendant with an open shift, for any unpaid order, and for one whose money is in
that shift.

## R16. News to other devices (FR-027)

**Decision**: A small in-memory service, `queue_news`, holds a counter for each shop. Every save that changes the
queue tells it after the save, and so does the recorder when a cycle starts or ends. It feeds a new event on the
web's live feed and two numbers in the answer of `/contact`: `queue_revision` and `released_revision`. The
counters start from the server's start time, so a restart makes everyone read once.

**Rationale**: Contact every 3 seconds plus one read stays under the 5 seconds of SC-006. It is the way payment
methods already work.

**Alternatives considered**: A stream to the tablets: a second connection to keep alive beside `/contact`.
A revision from the tables: needs five of them, and cycles.

## R17. What the tablet gets, and the rule it shares

**Decision**: `GET /queue` gives every unreleased order with its entries, `GET /released-orders` those released in
the last 30 days in the same shape. The app replays the entries together with its own unsent ones and shows the
result, online and offline. The function exists on the server and in the app, and both are tested with one file,
`tests/fixtures/queue_orders.json`, as 015 does with `payment_qr.json`.

What needs the plugs is worked out by the server alone: the machine's state, and R5's "started again".

**Rationale**: Offline steps must show at once and an undo must find the earlier state, so the app needs the
entries. The server stays the only judge: it replays by itself and takes no stage from a tablet.

**Alternatives considered**: Sending stages and letting the app move them forward: a second, slightly different
rule in the app, and no undo offline.

## R18. Queue without a shift

**Decision**: The tabs show also when no shift is open, with a new tab `Queue` after `Sell`. Then Sell, Shift and
Stock show the form that opens a shift, as today's single screen does, and Queue works. Taking a payment asks to
open a shift first.

**Rationale**: FR-014 and the edge case "No shift is open".

## R19. Build order beside other work

**Decision**: Server and web first, with nothing taken from 013 US7. The app's parts without screens (entries,
kept answers, the replay) next: they touch none of the PIN lock's files. The app's screens last, after 013 US7 is
merged. The lowest accepted app version becomes 4 with the app's own step, and the shop's server is not updated
between the two.

**Rationale**: `Screen.kt`, `AttendantApp.kt`, `AccountSheet.kt` and `strings.xml` are the PIN lock's.
Version 3 sells with a machine, which the new server refuses.

## R20. Tests

**Decision**: One test for each scenario, named `f014_…` after it. Beside them:

- the shared file of R17, run by Rust and by Kotlin;
- a generated suite of days: sales paid now and later, steps, corrections, closings, voids and undone payments,
  each day played online and again with random waiting and order of arrival. It checks SC-004, SC-005, SC-007 and
  SC-009;
- race tests with the retrying save: two put-ins, two payments and two sales at once;
- a name search through every table after the clock moved 31 days (SC-008);
- browser tests with axe for the owner's queue, and app tests for screen reader text and stages without colour.
