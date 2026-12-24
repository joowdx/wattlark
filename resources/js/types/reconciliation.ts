/** Sales against counted cycles (004 contracts/ui-props.md). Every word comes from the props. */
export type ReconciliationPeriod =
    | {
          kind: 'shift';
          shift_id: string;
          attendant: string;
          opened_ms: number;
          closed_ms: number | null;
      }
    | {
          kind: 'days';
          from: string | null;
          to: string | null;
          attendant: string | null;
      };

/** A shift open at the same time, counted together with the page's own (013 AS6-7). */
export type TogetherShift = {
    id: string;
    attendant: string;
    opened_ms: number;
    closed_ms: number | null;
};

export type Verdict =
    | 'not_metered'
    | 'not_validated'
    | 'more_counted'
    | 'cannot_check'
    | 'more_sold'
    | 'uncertain'
    | 'matches';

export type Stretch = {
    from_ms: number;
    to_ms: number;
    /** Still going: "until now". */
    open: boolean;
    cause: string;
    cause_label: string;
    shop_wide: boolean;
};

export type MachineRow = {
    machine: {
        id: string;
        name: string;
        kind: 'washer' | 'dryer';
        active: boolean;
    };
    sold: number;
    voided: number;
    voided_after_close: boolean;
    pending: number;
    owed: number;
    counted: number;
    counted_low: number;
    at_least: boolean;
    counted_label: string;
    uncertain_cycles: number;
    in_grace: number;
    unrecognised: number;
    unrecognised_ms: number[];
    verdict: Verdict;
    by: number | null;
    verdict_label: string;
    causes_label: string | null;
    hint_label: string | null;
    stretches: Stretch[];
    href: string;
};

export type ReconciliationTotals = {
    sold: number;
    counted: number;
    at_least: boolean;
    by_verdict: Record<Verdict, number>;
};

/** Sold washes and dries that no machine has: waiting when the period ended, or not done. */
export type SoldLoads = {
    waiting: { washes: number; dries: number };
    not_done: {
        order_id: string;
        number: number;
        kind: 'washer' | 'dryer';
        reason: string;
        attendant: string;
        ts_ms: number;
    }[];
};

/** `no_shift` is there only on what no shift owns. */
export type TimelineEntry = { no_shift?: true } & (
    | {
          kind: 'put_in';
          ts_ms: number;
          attendant: string;
          number: number;
          item: string;
          owed: boolean;
          state: 'recorded' | 'void_pending' | 'voided' | 'void_rejected';
          state_label: string;
      }
    | {
          kind: 'cycle';
          started_ms: number;
          ended_ms: number | null;
          status: 'in_progress' | 'complete' | 'incomplete';
          flags: string[];
          flags_label: string | null;
          in_grace: boolean;
      }
    | { kind: 'stretch'; stretch: Stretch }
    | { kind: 'unrecognised'; started_ms: number; ended_ms: number | null }
);
