# Research: Running Machines and Updates

Read for this: the queue's steps, replay and view, the cycle detectors, the tablet's records and kept answers, the
ledgers behind the history check, server start, and the framework's database and console documents.

## Findings

- Both apps already know that a machine runs and list it last, but picking it asks nothing. The server never looks.
- A cycle's end is dated back to the last activity. It is only known after a quiet time: 2 minutes after a final
  spin, at most 10 minutes otherwise (`abandon_quiet_ms`). So a machine that stopped a minute ago still says
  `Running`, and that is the usual case for "it has stopped".
- A start within that quiet time can become part of the old cycle instead of a new one.
- Updating the app over the old one, and starting a newer server, end no enrolment today. What ended it was the
  rebuild of the shop's data: the new database had no devices.
- A tablet numbers its records from 1 and never starts again. A new database that expects 1 would call every
  earlier record missing (013), and the tablet would ignore answers that seem older than its own.

# Decisions

## R1. When a machine counts as running

**Decision**: The state that the screens show: `Running` from the machine's open cycle and its plug's recording.
No plug or an offline plug means not known, which asks nothing. The server works it out inside the save of the
step (FR-004). Only a step made online is checked; one that waited is stored as it is (FR-007).

**Rationale**: One rule, so the question never contradicts the screen.

**Alternatives**: The plug's power alone: wrong during soaking. Asking when not known: asks for every machine
without a plug, and nobody could check the answer.

## R2. The answer

**Decision**: `put_in` and `move` get an optional `running`: `in_it` or `stopped`. Without it, a running machine is
refused with `409 machine_running`, before `machine_taken`. The answer is stored on the queue entry, in the change
history, and shown in the order's history (FR-005). An answer for a machine that is not running is accepted and
stored: the state may have changed while the question was open.

**Rationale**: `others` (014) says what became of another order. `running` says something about the machine. Kept
apart, each has one rule and neither changes the other.

**Alternatives**: More values for `others`: mixes two facts and has no value for an empty machine. A reason text:
cannot be used by R4.

## R3. One question, never two

**Decision**: A client asks once and sends both fields.

| Machine | Answers | Sent |
|---|---|---|
| Runs, holds no other order | They are already in it / It has stopped | `in_it` / `stopped` |
| Runs, holds Ben's order | Both are in it / It has stopped, Ben's were taken out | `together`+`in_it` / `taken_out`+`stopped` |
| Not running, holds Ben's order | as in 014 | as in 014 |

Ben's taken out and Ana's already started is not a third answer. The attendant goes back and marks what happened to
Ben's clothes, and the machine then asks the first question. The server accepts every combination.

**Rationale**: SC-002 allows one more tap. A third answer would be read each time for a rare case.

**Alternatives**: Two questions in a row: two taps.

## R4. Whose run it is after "it has stopped" (FR-006)

**Decision**: After `stopped`, an open cycle that started before the step is not this order's for as long as a
stopped machine can still look like running: until step time + the machine's `abandon_quiet_ms`. The server gives
this time as `old_run_until_ms`. Until then both clients show only the machine's name.

- The old cycle ends, dated back to before the step: 014's rule ignores it already. The next start is this order's.
- A new cycle starts: it is this order's at once, as in 014.
- The machine was started again so soon that the start joined the old cycle: its end is after the step, so it is
  this order's when it finishes. While it goes on past `old_run_until_ms` it shows as running.
- After `in_it`, the open cycle is this order's, as in 014. It also is when it turns out to have ended before the
  step: a machine still looks like running for `abandon_quiet_ms` after its end, and the end is dated back. `still
  in it` ends this: from then on only a cycle that had not ended by that step is the order's.
- An answer is about the cycle of the machine that was going when it was given: the last one that had started,
  unless it had ended more than `abandon_quiet_ms` before. Of the answers about one cycle the last one that was
  given by the time a run went in counts for that run, whoever gave it, also when that order has left the machine
  or the queue. So a cycle that was said to have stopped is nobody's who went in at that step or after it, and the
  next start is everybody's. A lone `in_it` ends an earlier `stopped`.
- `in_it` that joins other clothes is no answer: it is so as it was for those. That is `in_it` with `together`
  ("Both are in it"), and `in_it` for a second wash of the order whose first wash is in the machine.
- With such an `in_it` the clothes have the cycles as those that were in the machine had them then: of these the ones
  that went in last, or were last said to be still in it, when that was up to `abandon_quiet_ms` earlier. So a run
  that had ended before those went in, and that nobody was asked about, is not theirs either. When the machine had
  started again by then, the runs before that start are not theirs: they went in with the one that was going (AS1-4).
  Nothing that comes of those later changes it: not a move, not a later `still in it`, and not that they left the
  machine or the queue.
- Answers of the same moment count in the order in which they arrived.
- An answer taken back counts for nobody. An undo that did nothing, because another step came between, takes none
  back.
- A move to another machine takes what is said with it: for `stopped` cycles count from the move, for `in_it` from
  the quiet time before it. Moved back without an answer, it is in the machine as it was before it was moved away:
  what was said when it went in there counts again. A machine it had not been in has the cycles since it was put in,
  without those that were said to have stopped by the move. `still in it` counts only for the machine that it was
  said of.

**Rationale**: A machine that really stopped cannot show an open cycle after that time, so one that does has been
running since. The plug decides, not the attendant (principle III). A time instead of a message means no client
has to be told when it passes.

**Alternatives**: Ignoring the old cycle for good: a load started within the quiet time would never be shown as
running or finished, which happens often. Splitting cycles at the step: the count would depend on attendants
(FR-010, principle III).

## R5. The lists

**Decision**: Order: free, not known, finished or holding an order, then running under the heading `Running`. With
no free machine the list says so. The rule stays one function on each side, `pickable` on the web and its twin in
`MachinePicker.kt`. The app's view model gets the machine states it lacks today, so the question comes without
a trip to the server. A `409 machine_running` opens the same question (AS1-7). Offline: no states, no heading.

**Rationale**: FR-001, and the spec's edge cases. The server stays the one that decides.

**Alternatives**: Greying out running machines: the owner wants a load that was started first to be markable.

## R6. Updates of the app and the server (US2)

**Decision**: No change of behaviour; tests hold it. The app is updated by installing over it, never by removing
it. That needs the same signing key each time, which is this computer's debug key today: a copy goes into the
shop's `data/` folder. The version becomes 6, and the server accepts 6 and up, because version 5 does not know
`machine_running`.

**Rationale**: The key is the one thing whose loss would force a removal. Android can also change to another key
later without a removal (key rotation, Android 9 and up).

**Alternatives**: A release key now: the tablet would have to be enrolled once more for nothing.

## R7. The rebuild is a command of the new server version

**Decision**: `wattlark:rebuild`, run with the server stopped. It takes the server's lock, so neither can run
beside the other. It never changes the live file: it builds a new one beside it and swaps by renaming, as the last
step (FR-018). Steps are in [rebuild-command.md](contracts/rebuild-command.md).

- The tables are made by the same program, started as `migrate` on the new file. The framework has no public
  way to run migrations from code.
- The live data is mostly of the version before. The full check of a server start reads it with today's tables, so
  it would call every old file broken. The command checks the chain of the history, whose table has the same
  columns. The rows themselves were checked by the old version at its last start.
- The profiles that come with the program are put in before the machines, which name them. A server start does that
  too late. Their ids follow from key and version, so a machine finds the same one.
- Receipt photos are copied with the rest in the first step and removed from the live folder in the last one. Moving
  them at the end would leave a time without a full copy.
- Rows are copied by the columns both files have, with the same ids, in one transaction. A new column without a
  default stops the rebuild with its name, and nothing has changed.
- The new file must pass the check that every server start does (`AuditGate`) before the swap.
- Before the swap the old file's journal is written back and closed, so no old journal can meet the new file.

**Rationale**: Principle VI: the owner's shop has one computer and no internet. A command can ask, show and stop.

**Alternatives**: A button on the web: the server would replace the file it runs on. Migrations that change old
tables: the owner decided against keeping old data before the first real use, and edits in place need a rebuild.
Export and import as text: a second format to keep right, with secrets in it.

## R8. What is carried over

**Decision**: As listed in [data-model.md](data-model.md#carried-over). Prices, payment methods and codes: the
current ones only, since older ones serve old sales. Stock on hand becomes one opening entry for each counted
product; less than zero becomes 0 and is named in the list; a product never counted stays so. Plugs stay on
their machines, from the time of the rebuild on.

The numbers each tablet holds are kept with the last one given: a tablet keeps up to 200 and would otherwise sell
with a number that the server refuses or gives to someone else. A number on a bag whose sale waits for the owner is
left out: with the sale gone the number would look unused, and two bags could get it. The same holds for the last one given when an order used it; it is carried without its tablet.

An open shift is left out like all shifts and named in the list. The tablet learns that no shift is open and asks for
a new one.

**Alternatives**: Starting order numbers again at 1: two bags in the shop could have one number.

## R9. Records before the rebuild are not missing (AS3-7)

**Decision**: `phones.records_before` holds the last record number stored before the rebuild. "Last received" is
never below it, and looking for gaps starts after it. A gap that was open before the rebuild is named in the list
and not carried over.

**Alternatives**: Telling tablets to start again at 1: each would have to be reached, and an old record could then
take the number of a new one.

## R10. Which devices stop a rebuild (FR-017)

**Decision**: Any device not removed whose last contact said that records wait. It is named with the number and the
time. Its owner lets it connect, or removes the device. The list also shows when each device was last seen, because
a tablet that was offline since may hold records nobody knows of. Those arrive after the rebuild and are judged
like any late record (013): what cannot be stored is held for the owner.

**Alternatives**: Stopping for any device not seen today: a lost tablet would block the shop for ever.

## R11. The first entry of the new history (FR-019)

**Decision**: A new action `carry_over`. The first entry is about the shop: who, when, the name of the copy, how
many rows were kept and left out, and the last link and length of the old history, so that the copy can be proved to
be the one. After it, one entry for each user, vendor account, plug, machine, plug on a machine, device, item with its
price, payment method and opening stock, as in [data-model.md](data-model.md#audit_log). The ledger checks accept
those of prices, methods and stock without exceptions.

**Rationale**: Principle II wants every write to devices and users in the history, and a count would not show an
account that was slipped in. The old history is not lost: it is in the copy, and its last link ties the two. A machine
without a plug also shows since when from its first entry.

**Alternatives**: Copying the old history: it speaks of sales that are not there, so its check would fail.

## R12. Is a rebuild allowed at all by principle II?

**Decision**: Yes, as the owner's own act: the full history is kept in a copy that is never overwritten, the new
one says so in its first entry, and the command needs the computer itself, not an account in the shop. Once the
shop sells for real, data moves by ordinary migrations. The command says how many sales it leaves out.

## R13. Tests

Every scenario gets a test named after its ID, written first. What needs more than one request:

- **AS1-7**: the state changes between opening the list and the step, on the server, the web and the app.
- **SC-001**: generated days with machines starting and stopping between steps; no attended step without an answer
  is stored on a running machine, and no waited one is refused.
- **R4**: replayed cycles: stopped and closed, new cycle, start joined to the old one, wrong `Running` for hours.
- **AS2-1 to AS2-3, SC-003**: an app with an enrolment, a PIN and waiting records gets five newer versions on an
  emulator, by a script; five server starts with different versions in a server test.
- **AS3-6**: the rebuild is made to fail at each of its steps; the live file is the same byte for byte.
- **An old file**: the rebuild also runs on a file with the tables of before 017, as the shop's own is.
- **FR-010**: 014's generated days run with both answers mixed in; the check's totals do not change.
