//! What was sold and what was counted, per machine (data-model.md `MachineRow`, research R8).

use super::{CycleIn, RunIn};
use crate::models::{CycleStatus, SaleState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sold {
    pub sold: i64,
    pub voided: i64,
    pub voided_after_close: bool,
    pub pending: i64,
    /// Those of `sold` that are not paid yet.
    pub owed: i64,
}

/// Voided runs are left out; pending and rejected voids still count. `closed_ms` gives the
/// close of a run's shift, to tell a void approved after the close.
pub fn sold<'a>(
    runs: impl IntoIterator<Item = &'a RunIn>,
    closed_ms: impl Fn(&RunIn) -> Option<i64>,
) -> Sold {
    runs.into_iter().fold(Sold::default(), |mut t, run| {
        t.owed += i64::from(run.owed && run.state != SaleState::Voided);
        match run.state {
            SaleState::Recorded | SaleState::VoidRejected => t.sold += 1,
            SaleState::VoidPending => {
                t.sold += 1;
                t.pending += 1;
            }
            SaleState::Voided => {
                t.voided += 1;
                let after = run
                    .approved_ms
                    .zip(closed_ms(run))
                    .is_some_and(|(a, c)| a > c);
                t.voided_after_close |= after;
            }
        }
        t
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    pub counted: i64,
    /// `counted` less the uncertain splits (research R6).
    pub low: i64,
    pub in_grace: i64,
    pub uncertain_cycles: i64,
    pub not_validated: bool,
}

/// Every attributed cycle counts once, running or not; `in_grace` marks those the grace window
/// moved into a shift.
pub fn counted<'a>(cycles: impl IntoIterator<Item = (&'a CycleIn, bool)>) -> Counted {
    let cycles: Vec<(&CycleIn, bool)> = cycles.into_iter().collect();
    let mut t = cycles
        .iter()
        .fold(Counted::default(), |mut t, &(cycle, in_grace)| {
            t.counted += 1;
            t.in_grace += i64::from(in_grace);
            t.uncertain_cycles +=
                i64::from(cycle.status == CycleStatus::Incomplete || cycle.spans_gap);
            t.not_validated |= cycle.profile_not_validated;
            t
        });
    t.low = t.counted - uncertain_splits(cycles.iter().map(|(c, _)| *c));
    t
}

/// A run of k consecutive `boundary_uncertain` cycles may be as few as one: k − 1 splits each.
pub fn uncertain_splits<'a>(cycles: impl IntoIterator<Item = &'a CycleIn>) -> i64 {
    let mut cycles: Vec<&CycleIn> = cycles.into_iter().collect();
    cycles.sort_by_key(|c| c.started_ms);
    let (mut splits, mut run) = (0, 0);
    for c in cycles {
        if c.boundary_uncertain {
            splits += i64::from(run > 0);
            run += 1;
        } else {
            run = 0;
        }
    }
    splits
}
