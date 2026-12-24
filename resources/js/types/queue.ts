import type { MachineStatus } from './index';

// The queue page's props (014 contracts/owner-web.md), as src/http/resources/orders.rs sends them.

export type Stage =
    | 'to_wash'
    | 'washing'
    | 'to_dry'
    | 'drying'
    | 'to_fold'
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
    /** Why it was not done. */
    reason: string | null;
};

export type OrderRow = {
    id: string;
    number: number;
    name: string | null;
    stage: Stage;
    since_ms: number;
    sold_ms: number;
    last_entry: string | null;
    undoes_next: string | null;
    runs: RunRow[];
    void: 'requested' | 'voided' | null;
    released: {
        ms: number;
        by: string;
        /** Why it was released before it was ready. */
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
    machines: QueueMachine[];
    server_now_ms: number;
    /** Those of the last 30 days, the last one first; there once the page asked for them. */
    released?: OrderRow[];
};

export type RunSent = Pick<RunRow, 'kind' | 'no'>;

/** What happened to the clothes another order had in the machine. */
export type Others = 'taken_out' | 'together';

/** One step as it is sent. */
export type StepSent =
    | {
          step: 'put_in' | 'move';
          run: RunSent;
          machine_id: string;
          others?: Others;
      }
    | { step: 'take_out' | 'still_in'; run: RunSent }
    | { step: 'not_done'; run: RunSent; reason: string }
    | { step: 'packed' }
    | { step: 'released'; reason?: string }
    | { step: 'undo'; undoes: string; reason?: string };
