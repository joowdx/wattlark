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
| `asks_photo` | TEXT NOT NULL | as sold: `no`, `optional`, `required`; default `no`; `no` for a product |
| `tracked` | INTEGER NOT NULL | as sold; 1 only when the item's kind is `service` |
| `no_photo` | TEXT NULL | why one or more of its single items lack a required photo: `camera`, `space`, `skipped` (Counter only) |

A package line itself has `asks_photo` `no`, `tracked` 0 and no `no_photo`; its parts have them. Rows are never
changed, as today. Whether a photo can be added, or the last one removed, is judged by this `asks_photo` and never by
the setting of now.

The sign of `no_photo` is shown for each single item that asked for a required photo and has none that stands. It goes
from an item when a photo is added to it later.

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
| `piece` | INTEGER NOT NULL | the single item: 1 to the quantity of the line; for a part, to the quantity of the line times that of the part (trigger) |
| `position` | INTEGER NOT NULL | 1 to 5; of the photos that stand, once for each single item (trigger) |
| `sha256` | TEXT NOT NULL | 64 characters, of the large picture |
| `taken_ms` | INTEGER NOT NULL | not after the sale, or not after its change; as certain as the `time_certain` of that one |
| `change_id` | NULL | the row of `service_photo_changes` that brought it, of the same sale, line, part and piece; NULL when it came with the sale; UNIQUE |

Never changed or removed (triggers). A photo **stands** when no row of `service_photo_changes` has it as
`removed_photo_id`. Of the photos of one single item that stand, a fingerprint is there once (trigger). Index on
(`sale_id`, `sha256`).

### `service_photo_changes`: a photo added, replaced or removed after the sale

| Column | Type | Rule |
|---|---|---|
| `id` | PRIMARY KEY | UUID |
| `shop_id` | NOT NULL | |
| `order_id` | NOT NULL | (`order_id`, `shop_id`) belongs to `orders`; the order of that sale |
| `sale_id`, `sale_line_id`, `sale_part_id`, `piece` | | as in `service_photos` |
| `change` | TEXT NOT NULL | `added`, `replaced`, `removed` |
| `removed_photo_id` | NULL | exactly for `replaced` and `removed`; a photo of the same single item; UNIQUE |
| `user_id` | NOT NULL | who |
| `phone_id` | NULL | the device; NULL from the web |
| `ts_ms` | INTEGER NOT NULL | when it was made |
| `arrived_ms` | INTEGER NOT NULL | not before `ts_ms` |
| `time_certain` | INTEGER NOT NULL | 0 or 1, default 1 |
| `submit_key` | TEXT NOT NULL | 16 to 64 characters; once for each shop; the key of the tablet's record, or that of the page |

Never changed or removed (triggers). `added` and `replaced` have exactly one row of `service_photos` with this
`change_id`, written in the same save. A `replaced` one takes the `position` of the photo it replaces, an `added` one
the lowest free one.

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
is not public. Drafts of the web are in `drafts/{shop}/{sha256}.jpg` on the same disk, without a row, for 24 hours
([R9](research.md)).

## Rules on save

| Rule | From | Answer |
|---|---|---|
| Settings only on washing, drying and service; `tracked` only on service | FR-001, FR-021 | `422` on the field |
| Only the owner | FR-003 | `403` |
| Required photo missing on a single item, and no reason given | FR-006 | `422 photo_needed` |
| Required name missing, or only spaces | FR-012 | `422 name_needed` |
| More than 5 photos on a single item; the same photo twice on it; a `piece` that is not there | FR-007 | `422` |
| A draft that is gone | R9 | `422 photo_gone` |
| A change when the photos of that thing are locked ([below](#when-photos-can-change)) | FR-016 | `409 photos_locked` |
| A change that takes the last photo of one whose `asks_photo` as sold is `required` | FR-016 | `422 photo_needed` |
| A change of a photo that no longer stands | FR-029 | `409 photo_changed` |
| Added when 5 stand | FR-007 | `409 photos_full` |
| Photos on a line or part that asked for none | R3 | `422` |
| `before_ms` outside 0 to 86,400,000 | R4 | `422` |
| An order number, exactly when the sale has a wash, a dry or a tracked service | FR-013 | as in 014 |
| A file that matches no photo of the sale or the change | FR-029 | `409 photo_differs` |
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

## When photos can change

| Thing | Open | Locked |
|---|---|---|
| Tracked service | the services of the order are To do | from `started` |
| Wash or dry | no `put_in` of the order stands | from the first one that stands |
| Service that is not tracked | never | from the sale |
| Anything in a sale without an order, or in an order that is released or voided | never | |

Undoing the step opens them again.

| A change | Is judged by |
|---|---|
| made with a connection, or in the owner's Queue | the steps as they are now |
| that waited on a tablet | the steps as they were at its `ts_ms`, of those the server knows |
| that the owner accepts | the steps as they are now, so it can be stored after the start was undone |

The other rules, such as 5 photos or a photo that no longer stands, always look at the photos as they are now.

A start that was made earlier on another tablet can arrive after the change. The change then stays, and is marked **The
work had already started** for the owner. The mark is worked out when asked, never stored: by the steps known now, the
photos were locked at the `ts_ms` of the change. A change that the owner accepted after such a start has it too.

## State of a photo

Worked out when asked, never stored.

| State | When | Words for the owner |
|---|---|---|
| Waiting | no file yet, and the tablet that took it is in use: that of the change that brought it, else that of the sale | Still on the tablet |
| Never | no file, and that tablet was removed, or the photo came from the web | Never arrived |
| Here | the file is there and matches | The photo taken for this sale; for one that came later, "The photo taken for this change" |
| Changed | the file does not match its fingerprint | This file was changed after it arrived |
| Missing | a row says it arrived, but the file is gone | The file is missing on the server |
| Erased | `erased_ms` is set | Erased on {date} |

A photo that is Never becomes Here if the removed tablet still sends it.

## In the change history

| Entry | Holds |
|---|---|
| Item added | its three settings |
| Item changed | each changed setting, from and to |
| Sale | for each line or part: what was asked, `tracked`, `no_photo`, and of its photos the piece, fingerprint and time |
| Photos | the order, line, part, piece, the change, the fingerprint that went and the one that came |
| Queue step | `started`, `finished` and their undo, as the other steps |

Never in it: names (as in 014) and pictures. The check of the history compares `asks_photo`, `tracked`,
`no_photo` and `service_photos` with the sale's entry, as it does for the lines, and `service_photo_changes` with theirs.

## Keeping

| Sale | The 30 days start |
|---|---|
| With an order | when it has left the queue and is paid |
| Voided | at the void |
| Without an order | at the sale |

The daily run erases the name, both files of every photo, also of those that no longer stand, and the folder of a shop
with no files left. It also removes drafts older than 24 hours. `service_photos` and `service_photo_changes` stay and
say how many there were.

## When a shop starts over (017)

`catalogue_items` is carried with the three settings. A file from before 021 does not have them: then a wash and a dry
get `optional` for the name (FR-002), and everything else the defaults of the columns. The first history entry of each
item in the new file has the three settings too. The `order_names` of such a file are known and left out.

`service_photos`, `service_photo_changes`, `service_photo_files` and `sale_names` are left out, as sales are. The folder
of the photos goes into the copy, and out of the live data, with that of the receipts. The folder of the drafts is
emptied and not copied.

## On the tablet

| Kept | Where | Until |
|---|---|---|
| Settings of items | cached catalogue | the next catalogue |
| Photos of an open sale | memory | Confirm, or the sale is left |
| `service_photos` (key of the sale's or the change's record, fingerprint, enrolment, clock) | database | sent, or not needed any more |
| The large file of an unsent photo | sealed file, named by record key and fingerprint | the same |
| Small ones of the orders in its lists | sealed files, named by photo | the order leaves its lists; without a connection 90 days after the sale at the latest |
| Large ones that were loaded | memory | the order is closed |

The table `photos` of 015 stays for receipts, one for each record.
