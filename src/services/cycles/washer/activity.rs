//! What the washer grammar tracks between standbys, and how an activity opens, flags and ends.

use super::super::{Output, Tally};
use crate::models::{CycleFlag, IncompleteReason};

/// Activity since the last standby, whatever it turns out to be.
#[derive(Clone, Debug)]
pub(super) struct Activity {
    pub(super) started_ms: i64,
    pub(super) last_active_ms: i64,
    pub(super) total: Tally,
    pub(super) at_last_active: Tally,
    /// Standby came right after a gap and no activity has followed.
    pub(super) gap_pending: bool,
    pub(super) kind: Kind,
}

#[derive(Clone, Debug)]
pub(super) enum Kind {
    /// Not enough bumps yet to call it a cycle.
    Sensing {
        bumps: u32,
        /// The gap just before the first activity.
        gap_before: Option<(i64, i64)>,
        /// A gap inside the activity.
        gap_inside: Option<(i64, i64)>,
    },
    /// Activity with no washer signature.
    Unknown,
    Cycle(Cycle),
}

#[derive(Clone, Debug)]
pub(super) struct Cycle {
    pub(super) reason: Option<IncompleteReason>,
    pub(super) spans_gap: bool,
    pub(super) boundary_uncertain: bool,
    /// A spin ran with at most the profile's end tumbles after it: the cycle can end here.
    pub(super) after_spin: bool,
    /// A spin has run: from here on a run of bumps can be the next cycle's start.
    pub(super) spun: bool,
    /// Tumbles since the last spin.
    pub(super) tumbles: u32,
    /// Bumps since the last spin or tumble.
    pub(super) bumps: u32,
    /// The longest quiet since the last spin or tumble: where a new cycle would start.
    pub(super) split: Option<Split>,
}

/// A quiet between two activity readings where one cycle could end and the next begin.
#[derive(Clone, Copy, Debug)]
pub(super) struct Split {
    pub(super) quiet_ms: i64,
    pub(super) end_ms: i64,
    pub(super) end_tally: Tally,
    pub(super) start_ms: i64,
    /// From `start_ms` on, as the next cycle would count it.
    pub(super) tally: Tally,
    pub(super) at_last_active: Tally,
    /// A metering gap after `start_ms`: it belongs to the next cycle.
    pub(super) gap: Option<(i64, i64)>,
}

impl Cycle {
    pub(super) fn new(reason: Option<IncompleteReason>, spans_gap: bool) -> Self {
        Self {
            reason,
            spans_gap,
            boundary_uncertain: false,
            after_spin: false,
            spun: false,
            tumbles: 0,
            bumps: 0,
            split: None,
        }
    }
}

pub(super) fn open(a: &mut Activity, reason: Option<IncompleteReason>, out: &mut Vec<Output>) {
    out.push(Output::Opened {
        started_ms: a.started_ms,
    });
    a.kind = Kind::Cycle(Cycle::new(reason, false));
}

/// Flags the open cycle once.
pub(super) fn flag(a: &mut Activity, flag: CycleFlag, out: &mut Vec<Output>) {
    let Kind::Cycle(c) = &mut a.kind else { return };
    let set = match flag {
        CycleFlag::SpansGap => &mut c.spans_gap,
        CycleFlag::BoundaryUncertain => &mut c.boundary_uncertain,
    };
    if !*set {
        *set = true;
        out.push(Output::Flagged {
            started_ms: a.started_ms,
            flag,
        });
    }
}

/// Records the end of an activity at its last active reading.
pub(super) fn end(a: Activity, reason: Option<IncompleteReason>, out: &mut Vec<Output>) {
    let (energy_wh, peak_w) = (a.at_last_active.energy_wh, a.at_last_active.peak_w);
    out.push(match a.kind {
        Kind::Cycle(_) => Output::Closed {
            started_ms: a.started_ms,
            ended_ms: a.last_active_ms,
            reason,
            energy_wh,
            peak_w,
        },
        _ => Output::Unrecognised {
            started_ms: a.started_ms,
            ended_ms: a.last_active_ms,
            energy_wh,
            peak_w,
        },
    });
}
