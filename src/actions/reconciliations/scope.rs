//! What a period covers for each machine: the sale lines and cycles of the chosen shifts, or those
//! no shift owns, its unrecognised activity and what its plug could not see. Shared by the rows and
//! the machine timeline so both read the same things.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use super::attribution::{Attributed, attribute, together};
use super::stretches::{self, Span};
use super::verdict::{Facts, decide};
use super::{
    CycleIn, Inputs, LineIn, MachineIn, MachineRow, Period, ShiftIn, SpanIn, Stretch, counts,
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

    /// `Some(in_grace)` when something at `ts_ms` belongs here.
    fn ours(&self, ts_ms: i64) -> Option<bool> {
        let attributed = attribute(ts_ms, &self.inputs.shifts, self.grace_ms);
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

    /// A line with a shift is that shift's; one without goes by its time, as a cycle does.
    fn has_line(&self, line: &LineIn) -> bool {
        match (line.shift_id, &self.owner) {
            (Some(id), Owner::Shifts(ids)) => ids.contains(&id),
            (Some(_), Owner::NoShift(_)) => false,
            (None, _) => self.ours(line.ts_ms).is_some(),
        }
    }

    pub fn lines(&self, machine: Uuid) -> impl Iterator<Item = &'a LineIn> + '_ {
        self.inputs
            .lines
            .iter()
            .filter(move |l| l.machine_id == machine && self.has_line(l))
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
            self.closed.get(&l.shift_id?).copied().flatten()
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

/// The shop's first shift, sale without one, or cycle: nothing before it is blind time.
fn first_record(inputs: &Inputs) -> Option<i64> {
    let shifts = inputs.shifts.iter().map(|s| s.opened_ms);
    let lines = inputs.lines.iter().map(|l| l.ts_ms);
    let cycles = inputs.cycles.iter().map(|c| c.started_ms);
    shifts.chain(lines).chain(cycles).min()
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
