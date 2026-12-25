# Data Model: Photos and Names a Service Asks For

SQLite. Nothing is deployed, so migrations are edited in place. Tables of 018 (`sale_line_parts`, `package_parts`) are
taken as finished. Reasons are in [research.md](research.md).

## Changed tables

### `catalogue_items`

| Column | Type | Rule |
|---|---|---|
| `asks_photo` | TEXT NOT NULL | `no`, `optional`, `required`; default `no` |
| `asks_name` | TEXT NOT NULL | the same; saved as `optional` for a new wash or dry |
| `tracked` | INTEGER NOT NULL | 0 or 1, default 0 |

- Check: kinds `product` and `package` have `no`, `no`, 0.
- Check: `tracked` = 1 only for kind `service`.

### `sale_lines` and `sale_line_parts`

| Column | Type | Rule |
|---|---|---|
| `tracked` | INTEGER NOT NULL | as sold; 1 only when the item's kind is `service` |
| `no_photo` | TEXT NULL | why a required photo is missing: `camera`, `space`, `skipped` (Counter only) |

A package line itself has `tracked` 0 and no `no_photo`; its parts have them. Rows are never changed, as today.

### `sale_names` (was `order_names`)

| Column | Type | Rule |
|---|---|---|
| `sale_id` | PRIMARY KEY | (`sale_id`, `shop_id`) belongs to `sales` |
| `shop_id` | NOT NULL | |
| `name` | TEXT NOT NULL | 1 to 40 characters, no spaces at the ends |
| `ts_ms` | INTEGER NOT NULL | |

Can be erased. Changing one is allowed only when the sale made an order (trigger). `held_names` stays.

### `queue_entries`

- `step` may also be `started` and `finished`.
- Trigger: these two only for an order whose sale has a tracked line or part.

### `orders`

- Trigger `orders_of_a_run` becomes `orders_of_something_to_do`: the sale has a wash, a dry or a tracked service, on
  its own or in a package.

## New tables

### `service_photos`: a photo that was taken

| Column | Type | Rule |
|---|---|---|
| `id` | PRIMARY KEY | UUID |
| `shop_id` | NOT NULL | |
| `sale_id` | NOT NULL | (`sale_id`, `shop_id`) belongs to `sales` |
| `sale_line_id` | NOT NULL | a line of that sale |
| `sale_part_id` | NULL | a part of that line, when the photo is of an item in a package |
| `position` | INTEGER NOT NULL | 1 to 5; once for each line or part |
| `sha256` | TEXT NOT NULL | 64 characters, of the large picture |
| `taken_ms` | INTEGER NOT NULL | not after the sale; as certain as the `time_certain` of the sale |

Never changed or removed (triggers). A fingerprint is there once for each line or part. Index on (`sale_id`,
`sha256`).

### `service_photo_files`: the file of a photo

| Column | Type | Rule |
|---|---|---|
| `photo_id` | PRIMARY KEY | belongs to `service_photos` |
| `shop_id` | NOT NULL | |
| `bytes` | INTEGER NOT NULL | 1 to 307,200 |
| `small_bytes` | INTEGER NOT NULL | 1 to 20,480 |
| `arrived_ms` | INTEGER NOT NULL | |
| `erased_ms` | INTEGER NULL | set once, never taken back; nothing else changes (trigger) |

Files are on the disk `service-photos`, in `data/service-photos/{shop}/{photo}.jpg` and `{photo}-small.jpg`. The disk
is not public.

## Rules on save

| Rule | From | Answer |
|---|---|---|
| Settings only on washing, drying and service; `tracked` only on service | FR-001, FR-021 | `422` on the field |
| Only the owner | FR-003 | `403` |
| Required photo missing, and no reason given | FR-006 | `422 photo_needed` |
| Required name missing, or only spaces | FR-012 | `422 name_needed` |
| More than 5 photos on a line or part; the same photo twice on it | FR-007 | `422` |
| Photos on a line or part that asked for none | R3 | `422` |
| `before_ms` outside 0 to 86,400,000 | R4 | `422` |
| An order number, exactly when the sale has a wash, a dry or a tracked service | FR-013 | as in 014 |
| A file that matches no photo of the sale | FR-016 | `409 photo_differs` |
| A file that is no JPEG, over 300 KB or over 1600 pixels | FR-024 | `409 photo_differs` |

App records are checked by what they say was asked, and Counter sales by the settings of now (R3). Lines, photos,
order and change history are one save.

## Stages

| Part | Stages | Moved by |
|---|---|---|
| Laundry | as in 014 | machines, `put_in`, `packed` |
| Services | To do → In progress → Ready | `started`, `finished` |
| The order | Released | `released`, over both parts |

- An order has a part only when it has something in it. It is Ready when each of its parts is.
- A release before that is an early release with a reason.
- An undo takes back the last standing step of its part. While the order is released, the release goes first.
- `started` and `finished` count as handled, so an order with one is not dropped as untouched.
- A void takes the whole order out, as in 014.

## State of a photo

Worked out when asked, never stored.

| State | When | Words for the owner |
|---|---|---|
| Waiting | no file yet, and its tablet is in use | Still on the tablet |
| Never | no file, and its tablet was removed | Never arrived |
| Here | the file is there and matches | The photo taken for this sale |
| Changed | the file does not match its fingerprint | This file was changed after it arrived |
| Missing | a row says it arrived, but the file is gone | The file is missing on the server |
| Erased | `erased_ms` is set | Erased on {date} |

A photo that is Never becomes Here if the removed tablet still sends it.

## In the change history

| Entry | Holds |
|---|---|
| Item added | its three settings |
| Item changed | each changed setting, from and to |
| Sale | for each line or part: what was asked, `tracked`, `no_photo`, fingerprints and times of its photos |
| Queue step | `started`, `finished` and their undo, as the other steps |

Never in it: names (as in 014) and pictures. The check of the history compares `tracked`, `no_photo` and
`service_photos` with the sale's entry, as it does for the lines.

## Keeping

| Sale | The 30 days start |
|---|---|
| With an order | when it has left the queue and is paid |
| Voided | at the void |
| Without an order | at the sale |

The daily run erases the name, both files and the folder of a shop with no files left. `service_photos` stays and
says how many there were.

## When a shop starts over (017)

`catalogue_items` is carried with the three settings. A file from before 021 does not have them: then a wash and a dry
get `optional` for the name (FR-002), and everything else the defaults of the columns. The first history entry of each
item in the new file has the three settings too. The `order_names` of such a file are known and left out.

`service_photos`, `service_photo_files` and `sale_names` are left out, as sales are. The folder of the photos goes into
the copy, and out of the live data, with that of the receipts.

## On the tablet

| Kept | Where | Until |
|---|---|---|
| Settings of items | cached catalogue | the next catalogue |
| Photos of an open sale | memory | Confirm, or the sale is left |
| `service_photos` (record key, fingerprint, enrolment, clock) | database | sent, or not needed any more |
| The large file of an unsent photo | sealed file, named by record key and fingerprint | the same |
| Small ones of the orders in its lists | sealed files, named by photo | the order leaves its lists; without a connection 90 days after the sale at the latest |
| Large ones that were loaded | memory | the order is closed |

The table `photos` of 015 stays for receipts, one for each record.
