# App UI Contract: Pick a Machine

Changes to 014's app-ui "Pick a machine". The web uses the same words (FR-009).

## The list

1. Free machines, by name.
2. Machines whose state is not known: on the web those without a plug or with one that cannot be read. The app is not
   told which those are (010 research R18), so there they are among the free ones, with `No cycle seen`.
3. Finished ones and those that hold an order.
4. Heading `Running`, then the running ones, each with its picture, name, `Running` and the order in it.

No free machine, and none whose state is not known: `No washer is free.` or `No dryer is free.` above the list.
Without running machines there is no heading. Offline: one list by name, no heading, and 014's line about states.

The heading is a heading for TalkBack. A running machine is read as `Washer 2, Running, 28 Ben`.

## The question

It takes the place of the list in the same sheet, as 014's question does.

| Machine | Text | Buttons |
|---|---|---|
| runs, empty or this order's | `Washer 2 is running.` | `They are already in it`, `It has stopped`, `Back` |
| runs, another order | `Washer 2 is running with 28 Ben.` | `Both are in it`, `It has stopped, Ben's were taken out`, `Back` |
| does not run, another order | 014 | 014 |

Without a name: `order 28`, `It has stopped, order 28's were taken out`. With several: `Washer 2 is running with 28 Ben
and order 29.`, `All are in it`, `It has stopped, theirs were taken out`.

- `Back` returns to the list and records nothing (AS1-8).
- A state that changes while the question is open does not close it.
- A refusal `machine_running` opens this question with what the server said (AS1-7): it names the orders that the
  server named, all of them and no others, whatever the app last heard. The same goes for `machine_taken`.
- `Move to another machine` works the same (AS1-9). `Packed` does not ask (014).

## An order

History, which only the owner's web has (014): `Wash put in Washer 2. It was already running.` or `Wash put in Washer 2.
The machine had stopped.` For a move: `Wash is in Washer 2 instead.` and the same sentence.

Until `old_run_until_ms` its line says only `Washer 2`. After that, as in 014.
