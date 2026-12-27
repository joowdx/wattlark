import type { PictureLimit } from '@/lib/linePhotos';
import type { Family } from '@/lib/variants';
import type {
    Asks,
    CounterRow,
    ItemKind,
    MachineStatus,
    Money,
    NoPhoto,
    ServicePhoto,
    Till,
} from './index';

// The queue page's props (014 contracts/owner-web.md), as src/http/resources/orders.rs sends them.

export type Stage =
    | 'to_wash'
    | 'washing'
    | 'to_dry'
    | 'drying'
    | 'to_fold'
    | 'to_do'
    | 'in_progress'
    | 'ready'
    | 'released';

export type RunKind = 'washer' | 'dryer';

export type RunRow = {
    kind: RunKind;
    no: number;
    /** What it was sold as. */
    item: string;
    state: 'waiting' | 'in' | 'out' | 'not_done';
    machine: { id: string; name: string } | null;
    put_in_ms: number | null;
    /** When its machine ended the work on it, while it is still in it. */
    finished_ms: number | null;
    /** Its machine started again since: the clothes may be out. */
    again: boolean;
    /** Until when a run of its machine can be the one that was going when it had stopped. */
    old_run_until_ms: number | null;
    /** Why it was not done. */
    reason: string | null;
};

/** Something bought with an order; the parts of a package stand for it. */
export type SoldItem = {
    /** Its place in the sale, from 1. */
    line: number;
    /** Its place in the package of that line. */
    part: number | null;
    item_id: string;
    kind: ItemKind;
    /** As it was sold. */
    name: string;
    icon: string | null;
    colour: number | null;
    quantity: number;
    package: SoldPackage | null;
    tracked: boolean;
    /** The queue that a service went to when it was sold. */
    queue_id: string | null;
    /** As it was when it was sold. */
    asks_photo: Asks;
    /** The single items whose photos can still be changed. */
    open_pieces: number[];
    /** In the order taken. */
    photos: ServicePhoto[];
    /** Why it has none although one was required. */
    no_photo: NoPhoto | null;
    /** What was taken with its single items; a package's are with its first item (024). */
    add_ons: SoldAddOn[];
};

export type SoldAddOn = {
    /** The single item, from 1; for a package, which one of the packages. */
    piece: number;
    item_id: string;
    item_name: string;
    item_kind: ItemKind;
    icon: string | null;
    colour: number | null;
    quantity: number;
    tracked: boolean;
    queue_id: string | null;
    asks_photo: Asks;
    /** Why there is no photo although this required one and the item itself did not. */
    no_photo: NoPhoto | null;
};

/** The line of the sale that a package was; `line_no` tells two lines of one package apart. */
export type SoldPackage = {
    line_no: number;
    item_id: string;
    name: string;
    icon: string | null;
    colour: number | null;
    quantity: number;
    queue_id: string | null;
    /** Of the package itself, which its add-ons asked for; with its first item (024). */
    photos: ServicePhoto[];
};

/** A wash, a dry or a single item, as a mark or a release names it (028). */
export type Thing =
    | { run: RunKind; no: number }
    | { line: number; part?: number; piece: number; sale_id?: string };

export type QueueStep = {
    id: string;
    name: string;
    place: number;
    created_ms: number;
    removed_ms: number | null;
    /** Of a removed one: where the orders in it went. */
    before_id: string | null;
};

/** A queue that the owner made; one that was removed is still there for its old orders. */
export type Queue = {
    id: string;
    name: string;
    place: number;
    /** The one that every shop had. */
    original: boolean;
    /** A service on the price list goes to it. */
    has_services: boolean;
    removed_ms: number | null;
    /** The first step first; Ready and Released follow in every queue. */
    steps: QueueStep[];
};

/** A queue as a service on the price list names it. */
export type QueueName = Pick<Queue, 'id' | 'name'>;

/** A queue in use, in Setup: with the services that go to it, and its orders not released. */
export type QueueInUse = Pick<Queue, 'id' | 'name' | 'steps'> & {
    services: { id: string; name: string }[];
    orders: number;
    step_orders: Record<string, number>;
};

/** A release that stands. */
export type ReleaseNow = {
    id: string;
    ms: number;
    by: string;
    device: string | null;
    early: boolean;
    reason: string | null;
    things: Thing[];
};

/** A wash and the dry that goes with it, which are released together. */
export type LoadNow = {
    no: number;
    things: Thing[];
    /** The id of its release. */
    released: string | null;
};

export type ThingNow = {
    thing: Thing;
    /** The id of its step, or `ready`; it stays when it is out. */
    step: string;
    since_ms: number;
    by: string | null;
    /** As it was when marked. */
    step_name: string;
    undoes_next: string | null;
    /** The id of its release. */
    released: string | null;
};

/** What an order has in one queue. */
export type QueuePart = {
    queue_id: string;
    /** The lowest of its things, or `released`. */
    step: string;
    since_ms: number;
    things: ThingNow[];
};

/** How far the laundry of an order is (021 research R13). */
export type PartNow = {
    stage: Stage;
    since_ms: number;
    /** Its last step, which an undo takes back. */
    undoes_next: string | null;
};

export type OrderRow = {
    id: string;
    number: number;
    name: string | null;
    /** The lowest of all its parts. */
    stage: Stage;
    since_ms: number;
    sold_ms: number;
    last_entry: string | null;
    /** Null when it has no wash and no dry. */
    laundry: (PartNow & { loads: LoadNow[] }) | null;
    queues: QueuePart[];
    /** In the order of the sale. */
    items: SoldItem[];
    runs: RunRow[];
    void: 'requested' | 'voided' | null;
    /** What is still to be paid; null when nothing is. */
    owed: Money | null;
    releases: ReleaseNow[];
    /** Nothing of it is left. */
    released: {
        ms: number;
        by: string;
        /** The tablet it came from; null when released on the web. */
        device: string | null;
        /** It was not ready yet. */
        early: boolean;
        /** Why it was released before it was ready, or without payment. */
        reason: string | null;
    } | null;
};

export type QueueMachine = {
    id: string;
    name: string;
    kind: RunKind;
    status: MachineStatus;
    /** The orders in it. */
    orders: string[];
};

export type QueuePage = {
    orders: OrderRow[];
    /** The last one first. */
    released_today: OrderRow[];
    /** All of the shop, the removed ones too. */
    queues: Queue[];
    machines: QueueMachine[];
    server_now_ms: number;
    till: Till;
    photo_limit: PictureLimit;
    /** What is sold now, for what can be added to an order. */
    items: CounterRow[];
    families: Family[];
    /** Those of the last 30 days, the last one first; there once the page asked for them. */
    released?: OrderRow[];
    to_check: CheckRow[];
};

/**
 * A step of an order in the queue, or of one released lately, that the owner should look at. `by`
 * and `at_ms` are of the step or the payment that counts.
 */
export type CheckRow = { order_id: string; number: number } & (
    | {
          what: 'put_in_twice';
          kind: RunKind;
          /** Which of the order's washes or dries; null when it has one. */
          no: number | null;
          machine: string;
          by: string;
          at_ms: number;
      }
    | { what: 'released_twice'; by: string; at_ms: number }
    | { what: 'late_step' }
    | { what: 'paid_twice'; amount: Money; by: string; at_ms: number }
    | { what: 'added_after_release' | 'added_after_void' }
    | {
          what: 'added_twice';
          item: string;
          /** The single item, with its number when there are several. */
          with: string;
      }
);

/** An order on the list of those not paid. */
export type UnpaidRow = OrderRow & { sold_by: string };

/** Why a marked step changed nothing. */
export type NoEffect =
    | 'already_put_in'
    | 'not_put_in'
    | 'not_in_machine'
    | 'not_waiting'
    | 'runs_waiting'
    | 'packed'
    | 'released'
    | 'not_last'
    | 'no_such_run'
    | 'no_service'
    | 'already_started'
    | 'not_started'
    | 'already_finished';

/** A step on the order's own page, as src/http/resources/order_pages.rs sends it. */
export type OrderStep = {
    id: string;
    step:
        | 'put_in'
        | 'move'
        | 'take_out'
        | 'still_in'
        | 'not_done'
        | 'packed'
        | 'started'
        | 'finished'
        | 'released'
        | 'named'
        | 'undo';
    run: RunSent | null;
    /** The step it went to, as it was named then. */
    step_name?: string | null;
    /** What of the order it was; missing when it was all of it. */
    things?: Thing[] | null;
    machine: string | null;
    /** What was said about the machine, which ran. */
    running: Running | null;
    /** The step an undo takes back. */
    undoes: string | null;
    reason: string | null;
    by: string;
    /** The tablet it came from; null when marked on the web. */
    device: string | null;
    ts_ms: number;
    arrived_ms: number;
    /** It reached the server more than a minute after it was marked. */
    late: boolean;
    time_certain: boolean;
} & (
    | { outcome: 'stands' | 'taken_back'; why?: undefined }
    | { outcome: 'no_effect'; why: NoEffect }
);

type HeldOrder = Pick<OrderRow, 'id' | 'number' | 'name'>;

/** What nobody took out of a machine yet. */
export type MachineLoad = {
    orders: HeldOrder[];
    /** It started again since, so they may no longer be in it. */
    again: boolean;
};

/** An order's time in a machine; `to_ms` is null until it is taken out. */
export type MachineStay = HeldOrder & { from_ms: number; to_ms: number | null };

export type RunSent = Pick<RunRow, 'kind' | 'no'>;

/** What happened to the clothes another order had in the machine. */
export type Others = 'taken_out' | 'together';

/** What was said about a machine that ran: the clothes were in it already, or it had stopped. */
export type Running = 'in_it' | 'stopped';

/** What is said about a machine before an order goes in it. */
export type Said = { others?: Others; running?: Running };

/** One step as it is sent. */
export type StepSent =
    | ({ step: 'put_in' | 'move'; run: RunSent; machine_id: string } & Said)
    | { step: 'take_out' | 'still_in'; run: RunSent }
    | { step: 'not_done'; run: RunSent; reason: string }
    | { step: 'packed' }
    | {
          step: 'started';
          queue_id: string;
          from_step_id: string;
          to_step_id: string;
          things: Thing[];
      }
    | {
          step: 'finished';
          queue_id: string;
          from_step_id: string;
          things: Thing[];
      }
    /** Without things: all that is left. */
    | { step: 'released'; things?: Thing[]; reason?: string }
    | { step: 'undo'; undoes: string; things?: Thing[]; reason?: string };
