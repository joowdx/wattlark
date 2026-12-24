//! One machine's period as a single list in time order (004 US4). Every entry stands alone: no
//! sale points at a cycle and no cycle is named by mode or programme (FR-005).

use laravel::str::Uuid;

use super::reconcile::seen;
use super::scope::Scope;
use super::{CycleIn, Inputs, MachineRow, Period, Stretch};
use crate::models::SaleState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Stretch(Stretch),
    Sale {
        ts_ms: i64,
        recorded_by: Uuid,
        item: String,
        quantity: i64,
        state: SaleState,
    },
    Cycle {
        cycle: CycleIn,
        in_grace: bool,
    },
    Unrecognised {
        started_ms: i64,
        ended_ms: i64,
    },
}

impl Entry {
    /// By time, then stretch, sale, cycle, unrecognised activity.
    fn order(&self) -> (i64, u8) {
        match self {
            Self::Stretch(s) => (s.from_ms, 0),
            Self::Sale { ts_ms, .. } => (*ts_ms, 1),
            Self::Cycle { cycle, .. } => (cycle.started_ms, 2),
            Self::Unrecognised { started_ms, .. } => (*started_ms, 3),
        }
    }
}

/// An entry, and whether no shift owns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub entry: Entry,
    pub no_shift: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timeline {
    pub row: MachineRow,
    /// What no shift owns, when the period is days and there is something in it.
    pub no_shift: Option<MachineRow>,
    pub entries: Vec<Listed>,
}

/// `machine`'s rows and entries over `period`, or `None` when it is not one of the shop's.
pub fn timeline(
    inputs: &Inputs,
    period: &Period,
    machine: Uuid,
    grace_ms: i64,
    now_ms: i64,
) -> Option<Timeline> {
    let m = inputs.machines.iter().find(|m| m.id == machine)?;
    let scope = Scope::new(inputs, period, grace_ms, now_ms);
    let row = scope.row(m);
    let mut entries = entries(&scope, &row, false);
    let no_shift = Scope::no_shift(inputs, period, grace_ms, now_ms)
        .map(|apart| (apart.row(m), apart))
        .filter(|(row, _)| seen(row))
        .map(|(row, apart)| {
            entries.extend(self::entries(&apart, &row, true));
            row
        });
    entries.sort_by_key(|e| e.entry.order());
    Some(Timeline {
        row,
        no_shift,
        entries,
    })
}

fn entries(scope: &Scope, row: &MachineRow, no_shift: bool) -> Vec<Listed> {
    let machine = row.machine.id;
    let stretches = row.stretches.iter().cloned().map(Entry::Stretch);
    let sales = scope.lines(machine).map(|l| Entry::Sale {
        ts_ms: l.ts_ms,
        recorded_by: l.recorded_by,
        item: l.item_name.clone(),
        quantity: l.quantity,
        state: l.state,
    });
    let cycles = scope.cycles(machine).map(|(c, in_grace)| Entry::Cycle {
        cycle: c.clone(),
        in_grace,
    });
    let unrecognised = scope.unrecognised(machine).map(|u| Entry::Unrecognised {
        started_ms: u.started_ms,
        ended_ms: u.ended_ms,
    });
    stretches
        .chain(sales)
        .chain(cycles)
        .chain(unrecognised)
        .map(|entry| Listed { entry, no_shift })
        .collect()
}
