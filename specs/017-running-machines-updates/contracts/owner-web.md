# Contract: Owner's Web

Changes to 014's owner-web. List, question and words as in [app-ui.md](app-ui.md); shadcn components as today.

## Steps on an order

The form gets `running`, `in_it` or `stopped`, only with `put_in` and `move`. A running machine without it returns the
error `machine_running` on `machine_id`, and the picker opens the question. The web is always online, so every step is
checked.

## Page data

| Where | New |
|---|---|
| `runs[]` | `old_run_until_ms`, or null |
| history rows | `running`, or null |

## Devices

After a rebuild the list is as before. `Last seen` is the time before the rebuild until the device connects.

## Change history

The first row after a rebuild: `Set-up carried over from the data before`, with when, by whom, and the name of the copy.
After it, one row for each thing carried: `Carried over`, with its kind and name as in every other row.

A step on a machine that ran also says what was said: `said: already in it` or `said: it has stopped`.
