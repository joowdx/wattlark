//! What a period covers for each machine: the runs and cycles of the chosen shifts, or those
//! no shift owns, its unrecognised activity and what its meter could not see. Shared by the rows and
//! the machine timeline so both read the same things.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use super::attribution::{Attributed, attribute, together};
use super::stretches::{self, Span};
use super::verdict::{Facts, decide};
use super::{
    CycleIn, Inputs, MachineIn, MachineRow, NotDoneIn, Period, RunIn, ShiftIn, SpanIn, Stretch,
    Verdict, Waiting, counts,
};

enum Owner {
    Shifts(HashSet<Uuid>),
    /// Whatever no shift owns in this time.
    NoShift(Span),
}

pub struct Scope<'a> {
    pub inputs: &'a Inputs,
    pub shifts: Vec<&'a ShiftIn>,
    /// Those of `shifts` that only came with the chosen ones.
    pub together: Vec<Uuid>,
    owner: Owner,
    closed: HashMap<Uuid, Option<i64>>,
    windows: Vec<Span>,
    pub shop_stretches: Vec<Stretch>,
    pub waiting: Waiting,
    grace_ms: i64,
    now_ms: i64,
}

impl<'a> Scope<'a> {
    pub fn new(inputs: &'a Inputs, period: &Period, grace_ms: i64, now_ms: i64) -> Self {
        let chosen = chosen(inputs, period);
        let group = together(&inputs.shifts, chosen.clone());
        let shifts: Vec<&ShiftIn> = inputs
            .shifts
            .iter()
            .filter(|s| group.contains(&s.id))
            .collect();
        let windows = stretches::windows(shifts.iter().copied(), now_ms);
        Self {
            together: shifts
                .iter()
                .map(|s| s.id)
                .filter(|id| !chosen.contains(id))
                .collect(),
            owner: Owner::Shifts(group),
            closed: shifts.iter().map(|s| (s.id, s.closed_ms)).collect(),
            shop_stretches: stretches::shop(&inputs.events, &windows, now_ms),
            waiting: Waiting::at_end(inputs, period, grace_ms, now_ms),
            windows,
            shifts,
            inputs,
            grace_ms,
            now_ms,
        }
    }

    /// The days' time with no shift open (011 R5); one shift or one attendant has none.
    pub fn no_shift(
        inputs: &'a Inputs,
        period: &Period,
        grace_ms: i64,
        now_ms: i64,
    ) -> Option<Self> {
        let Period::Days {
            from_ms,
            to_ms,
            attendant: None,
        } = *period
        else {
            return None;
        };
        let days = (
            from_ms.or_else(|| first_record(inputs))?,
            to_ms.unwrap_or(i64::MAX),
        );
        let windows = stretches::no_shift(&inputs.shifts, days, grace_ms, now_ms);
        Some(Self {
            owner: Owner::NoShift(days),
            closed: HashMap::new(),
            shop_stretches: stretches::shop(&inputs.events, &windows, now_ms),
            waiting: Waiting::at_end(inputs, period, grace_ms, now_ms),
            windows,
            shifts: Vec::new(),
            together: Vec::new(),
            inputs,
            grace_ms,
            now_ms,
        })
    }

    /// The shop-wide stretches over both scopes' time.
    pub fn shop_stretches_with(&self, other: &Self) -> Vec<Stretch> {
        let windows = stretches::merge([&self.windows[..], &other.windows[..]].concat());
        stretches::shop(&self.inputs.events, &windows, self.now_ms)
    }

    fn attributed(&self, ts_ms: i64) -> Attributed {
        attribute(ts_ms, &self.inputs.shifts, self.grace_ms)
    }

    /// `Some(in_grace)` when something at `ts_ms` belongs here.
    fn ours(&self, ts_ms: i64) -> Option<bool> {
        let attributed = self.attributed(ts_ms);
        match (&self.owner, attributed) {
            (Owner::Shifts(ids), Attributed::Shift { id, in_grace }) if ids.contains(&id) => {
                Some(in_grace)
            }
            (Owner::NoShift((from, to)), Attributed::NoShift) if (*from..*to).contains(&ts_ms) => {
                Some(false)
            }
            _ => None,
        }
    }

    /// When the shift that `run` counts in closed.
    fn closed_ms(&self, run: &RunIn) -> Option<i64> {
        match self.attributed(run.ts_ms) {
            Attributed::Shift { id, .. } => self.closed.get(&id).copied().flatten(),
            Attributed::NoShift => None,
        }
    }

    pub fn runs(&self, machine: Uuid) -> impl Iterator<Item = &'a RunIn> + '_ {
        self.inputs
            .runs
            .iter()
            .filter(move |r| r.machine_id == machine && self.ours(r.ts_ms).is_some())
    }

    pub fn not_done(&self) -> impl Iterator<Item = &'a NotDoneIn> + '_ {
        let all = self.inputs.not_done.iter();
        all.filter(|n| self.ours(n.ts_ms).is_some())
    }

    pub fn cycles(&self, machine: Uuid) -> impl Iterator<Item = (&'a CycleIn, bool)> + '_ {
        self.inputs
            .cycles
            .iter()
            .filter(move |c| c.machine_id == machine)
            .filter_map(|c| self.ours(c.started_ms).map(|g| (c, g)))
    }

    pub fn unrecognised(&self, machine: Uuid) -> impl Iterator<Item = &'a SpanIn> + '_ {
        self.inputs
            .unrecognised
            .iter()
            .filter(move |u| u.machine_id == machine && self.ours(u.started_ms).is_some())
    }

    /// The machine's sold and counted over the period, and the verdict on them.
    pub fn row(&self, m: &MachineIn) -> MachineRow {
        let sold = counts::sold(self.runs(m.id), |r| self.closed_ms(r));
        let counted = counts::counted(self.cycles(m.id));
        let unrecognised_ms: Vec<i64> = self.unrecognised(m.id).map(|u| u.started_ms).collect();
        let own = stretches::machine(
            m.id,
            &self.inputs.events,
            &self.inputs.assignments,
            &self.windows,
            self.now_ms,
        );
        let unknown = !(own.is_empty() && self.shop_stretches.is_empty());
        let (verdict, by) = decide(&Facts {
            sold: sold.sold,
            low: counted.low,
            high: counted.counted,
            unknown,
            not_metered: stretches::not_metered(&own, &self.windows),
            not_validated: !m.validated || counted.not_validated,
        });
        MachineRow {
            machine: m.clone(),
            sold: sold.sold,
            voided: sold.voided,
            voided_after_close: sold.voided_after_close,
            pending: sold.pending,
            owed: sold.owed,
            counted: counted.counted,
            counted_low: counted.low,
            at_least: unknown,
            uncertain_cycles: counted.uncertain_cycles,
            in_grace: counted.in_grace,
            unrecognised_ms,
            unknown_ms: stretches::covered_ms(own.iter().chain(&self.shop_stretches)),
            stretches: own,
            maybe_unmarked: verdict == Verdict::MoreCounted && self.waiting.of(m.kind) > 0,
            verdict,
            by,
        }
    }
}

/// The shop's first shift, run or cycle: nothing before it is blind time.
fn first_record(inputs: &Inputs) -> Option<i64> {
    let shifts = inputs.shifts.iter().map(|s| s.opened_ms);
    let runs = inputs.runs.iter().map(|r| r.ts_ms);
    let cycles = inputs.cycles.iter().map(|c| c.started_ms);
    shifts.chain(runs).chain(cycles).min()
}

/// The shifts the period is about, with those open at the same time.
pub(super) fn group(inputs: &Inputs, period: &Period) -> HashSet<Uuid> {
    together(&inputs.shifts, chosen(inputs, period))
}

/// The shifts the period is about; `inputs.shifts` also holds their neighbours.
fn chosen(inputs: &Inputs, period: &Period) -> HashSet<Uuid> {
    inputs
        .shifts
        .iter()
        .filter(|s| match *period {
            Period::Shift(id) => s.id == id,
            Period::Days {
                from_ms,
                to_ms,
                attendant,
            } => {
                from_ms.is_none_or(|f| s.opened_ms >= f)
                    && to_ms.is_none_or(|t| s.opened_ms < t)
                    && attendant.is_none_or(|a| s.opened_by == a)
            }
        })
        .map(|s| s.id)
        .collect()
}
