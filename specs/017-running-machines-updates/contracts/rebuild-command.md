# Contract: `wattlark:rebuild`

Run on the shop's computer with the server stopped, by the new version of the program.

| Option | Meaning |
|---|---|
| `--by <name>` | the owner who does it; needed only when there is more than one owner |
| `--yes` | the explicit yes, for a run without a terminal |

## Order of work

1. Take the server's lock. Is the server running: `Stop the server first.`
2. Read the live data, which can be of an older version. Stop when the chain of its history is broken, or a device
   has records waiting (FR-017).
3. Show the list below and ask `Rebuild the shop's data now?` The default is no. Without a terminal and without
   `--yes`: stop.
4. Copy the data into a new folder: `data/before-rebuild-<date>-<time>/` with the database, `master.key`, the
   certificate and its key, and the receipt photos. Folder for the owner of the computer's account only. Does the name
   exist, or is a file missing in the copy: stop.
5. Make a new database file beside the live one, with its tables and the profiles that come with the program.
6. Copy the set-up in one transaction and write the first entries of the history.
7. Check the new file as a server start does.
8. Swap: the new file takes the live one's name.
9. Remove the live receipt photos that are in the copy.

A stop before step 8 removes the new file, leaves the live one as it was and says why. The copy of step 4 stays. When
step 9 fails, the rebuild is done; the message names the folder that is left.

## What it shows before the question

```text
Kept:      Fresh Bubbles, 4 accounts, 1 device, 6 machines, 6 plugs, 6 items, 2 payment methods
           Stock: Ariel 40, Downy 35 (set to 0: Detergent, was -2)
Left out:  1,204 sales, 1,180 orders (3 in the queue), 58 shifts (1 open), 2 records to check,
           photos of receipts and services, readings, cycles, the change history
Devices:   Counter tablet, last seen today 2:05 PM, nothing waiting
Copy:      data/before-rebuild-20261225-141500
```

## Results

| Exit | Case |
|---|---|
| 0 | done; prints the copy's folder and `Start the server.` |
| 0 | answered no: `Nothing was changed.` |
| 1 | stopped, with the reason and `Nothing was changed.` |

Records waiting: `Counter tablet has 3 records that were not sent (last seen today 2:05 PM). Let it connect first, or
remove it under Devices.`

No password, token or key is printed, and none is written to a log.
