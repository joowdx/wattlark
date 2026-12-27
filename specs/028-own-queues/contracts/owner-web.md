# Contract: Owner's site

Look: `mockups/web.html`, accepted by the owner on 2026-12-27. All controls are shadcn components.

## Routes

| Route | What |
|---|---|
| `GET /shops/{shop}/queues` | new page of Setup: the queues in use, each with its steps, services and orders not released, and the number of orders in each step; `revision` |
| `POST /shops/{shop}/queues` | `name`, `steps[]` (`name`) |
| `PATCH /queues/{queue}` | `name`, `steps[]` (`id` when it is there already, `name`), `removed[]` (`id`, `orders`), `revision` |
| `DELETE /queues/{queue}` | takes it out of use |
| `PUT /shops/{shop}/queues/order` | `queues[]`: the ids of all in use, in order |
| `PUT /shops/{shop}/kinds/order` | `kinds[]`: the five kinds |
| `GET /shops/{shop}/prices`, and saving an item or its variants | `queue_id` in place of `tracked`; `kinds` |
| `GET /shops/{shop}/counter` | `kinds`; items in that order |
| `GET /shops/{shop}/queue?in={queue}` | a tab; without `in`, Laundry |
| `POST /orders/{order}/steps`, `POST /orders/{order}/payments` | as in [attendant-api](attendant-api.md) "Marks" |

## Setup: Queues

Tab `Queues`, after Prices.

- Laundry is first in the list, with its stages, and says `Always there. Its steps follow the machines.` It has no buttons.
- Each queue has its name, its steps in a row, its services, and buttons to move it up or down, `Edit` and `Remove`.
- `Add queue` opens the form with To do and In progress filled in.
- The form: the name; the first step, name only; the own steps, each with its name and buttons to move it up, down and to
  remove it; `Add step`, off at five; then Ready and Released, which cannot be changed.
- Removing a step with orders says, in the form, before saving: `2 orders are in Drying. They go back to Cleaning.`
- `Remove` for a queue that is needed says why, and where to go: the services lead to Prices, the orders to the Queue.
- Leaving a form with changes asks first, as the other pages of Setup do.

## Prices

- A service has a field `Queue` in place of Track in Queue: a select with `None` and the queues in use. A new service has
  `None`. An add-on that is a service has it too. With variants there is one for all of them.
- `Order` opens the five kinds, each with up and down buttons, and `Save`. Closing it changes nothing. A kind that the shop
  does not have is there too.
- The buttons move the focus with the row, and a screen reader hears `Packages, now 1 of 5`.
- Under a service in the list is the name of its queue, in place of today's sign for Track in Queue.
- The list of Prices follows the order. So does the Counter.

## Queue, order, Released, Unpaid

- Tabs, groups, words, `Which one?`, `Release` and `Release some` as in [app-ui](app-ui.md), from 360 px. Rows to pick from
  are at least 44 px and show the photo of that item. The web mock-up has the picture of the service in its place.
- The owner can release without payment, with a reason, as today.
- Released has the orders of which nothing is left. The page of an order shows each release with its things.
- Unpaid and a payment say `Some released` for an order of which some is out.
- `Add` in an opened order offers only the items that are still in the shop.
- An old order found by search says the name of its queue and steps, also when they were removed.

## What the pages are given

Types in `resources/js/types/queue.ts`; the app works out the same from the entries (`queue/OrderReplay.kt`).

```ts
type Thing = { run: 'washer' | 'dryer'; no: number } | { line: number; part?: number; piece: number; sale_id?: string };
type QueueStep = { id: string; name: string; place: number; created_ms: number; removed_ms: number | null; before_id: string | null };
type Queue = { id: string; name: string; place: number; original: boolean; has_services: boolean; removed_ms: number | null; steps: QueueStep[] };

type ReleaseNow = { id: string; ms: number; by: string; device: string | null; early: boolean; reason: string | null; things: Thing[] };
type LoadNow = { no: number; things: Thing[]; released: string | null };          // id of its release
type ThingNow = { thing: Thing; step: string; since_ms: number; by: string | null; // step: an id, or 'ready'
                  step_name: string;                                               // as it was when marked
                  undoes_next: string | null; released: string | null };           // step stays when it is out
type QueuePart = { queue_id: string; step: string; since_ms: number; things: ThingNow[] };  // step: the lowest, or 'released'

OrderRow = as today, but:  laundry: (PartNow & { loads: LoadNow[] }) | null;  queues: QueuePart[]  (in place of services);
                           releases: ReleaseNow[]  (those that stand; `released` stays, for an order with nothing left)
SoldItem, SoldAddOn, SoldPackage: queue_id: string | null beside tracked; SoldItem: open_pieces: number[] in place of photos_open
QueuePage: queues: Queue[] in place of has_services (all of the shop, also removed ones)
```

- The stage of an order stays one of today's: `to_do` at a first step, `in_progress` at a step of the owner's, `ready`,
  `released`; the lowest of all parts.
- Loads: wash and dry with the same number; the last dry takes the washes that are left, the last wash the dries that are left.
- Page `Queues`: `shop`, `queues` (in use, each with `services: {id, name}[]`, `orders: number`, `step_orders: {[step]: number}`), `revision`.
- Prices, `Counter`: `kinds: ItemKind[]`; Prices also `queues: {id, name}[]`, and an item `queue_id`.
- A step that is sent: `started`, `finished`, `undo`, `released` with `things`, as in attendant-api "Marks".
