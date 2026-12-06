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
    stretches: Stretch[];
    href: string;
};

export type NoShiftCycles = {
    machine_id: string;
    name: string;
    count: number;
    times_ms: number[];
};

export type ReconciliationTotals = {
    sold: number;
    counted: number;
    at_least: boolean;
    by_verdict: Record<Verdict, number>;
};

export type TimelineEntry =
    | {
          kind: 'sale';
          ts_ms: number;
          attendant: string;
          item: string;
          quantity: number;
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
    | { kind: 'unrecognised'; started_ms: number; ended_ms: number | null };
