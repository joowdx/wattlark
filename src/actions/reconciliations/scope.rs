//! What a period covers for each machine: its sale lines, the cycles attributed to the chosen
//! shifts, its unrecognised activity and what its plug could not see. Shared by the rows and the
//! machine timeline so both read the same things.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use super::attribution::{Attributed, attribute};
use super::stretches::{self, Span};
use super::verdict::{Facts, decide};
use super::{
    CycleIn, Inputs, LineIn, MachineIn, MachineRow, Period, ShiftIn, SpanIn, Stretch, counts,
};

pub struct Scope<'a> {
    pub inputs: &'a Inputs,
    pub shifts: Vec<&'a ShiftIn>,
    ids: HashSet<Uuid>,
    closed: HashMap<Uuid, Option<i64>>,
    windows: Vec<Span>,
    pub shop_stretches: Vec<Stretch>,
    grace_ms: i64,
    now_ms: i64,
}

impl<'a> Scope<'a> {
    pub fn new(inputs: &'a Inputs, period: &Period, grace_ms: i64, now_ms: i64) -> Self {
        let shifts = chosen(inputs, period);
        let windows = stretches::windows(shifts.iter().copied(), now_ms);
        Self {
            ids: shifts.iter().map(|s| s.id).collect(),
            closed: shifts.iter().map(|s| (s.id, s.closed_ms)).collect(),
            shop_stretches: stretches::shop(&inputs.events, &windows, now_ms),
            windows,
            shifts,
            inputs,
            grace_ms,
            now_ms,
        }
    }

    /// `Some(in_grace)` when a start at `started_ms` belongs to one of the chosen shifts.
    fn ours(&self, started_ms: i64) -> Option<bool> {
        match attribute(started_ms, &self.inputs.shifts, self.grace_ms) {
            Attributed::Shift { id, in_grace } if self.ids.contains(&id) => Some(in_grace),
            _ => None,
        }
    }

    pub fn lines(&self, machine: Uuid) -> impl Iterator<Item = &'a LineIn> + '_ {
        self.inputs
            .lines
            .iter()
            .filter(move |l| l.machine_id == machine && self.ids.contains(&l.shift_id))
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
        let sold = counts::sold(self.lines(m.id), |l| {
            self.closed.get(&l.shift_id).copied().flatten()
        });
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
            counted: counted.counted,
            counted_low: counted.low,
            at_least: unknown,
            uncertain_cycles: counted.uncertain_cycles,
            in_grace: counted.in_grace,
            unrecognised_ms,
            unknown_ms: stretches::covered_ms(own.iter().chain(&self.shop_stretches)),
            stretches: own,
            verdict,
            by,
        }
    }
}

/// The shifts the period is about; `inputs.shifts` also holds their neighbours.
fn chosen<'a>(inputs: &'a Inputs, period: &Period) -> Vec<&'a ShiftIn> {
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
        .collect()
}
