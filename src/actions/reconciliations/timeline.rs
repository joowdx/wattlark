//! One machine's period as a single list in time order (004 US4). Every entry stands alone: no
//! sale points at a cycle and no cycle is named by mode or programme (FR-005).

use laravel::str::Uuid;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timeline {
    pub row: MachineRow,
    pub entries: Vec<Entry>,
}

/// `machine`'s row and entries over `period`, or `None` when it is not one of the shop's.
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
    let mut entries: Vec<Entry> = row.stretches.iter().cloned().map(Entry::Stretch).collect();
    entries.extend(scope.lines(machine).map(|l| Entry::Sale {
        ts_ms: l.ts_ms,
        recorded_by: l.recorded_by,
        item: l.item_name.clone(),
        quantity: l.quantity,
        state: l.state,
    }));
    entries.extend(scope.cycles(machine).map(|(c, in_grace)| Entry::Cycle {
        cycle: c.clone(),
        in_grace,
    }));
    entries.extend(scope.unrecognised(machine).map(|u| Entry::Unrecognised {
        started_ms: u.started_ms,
        ended_ms: u.ended_ms,
    }));
    entries.sort_by_key(Entry::order);
    Some(Timeline { row, entries })
}
