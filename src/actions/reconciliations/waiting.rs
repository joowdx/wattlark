//! What was sold and still waiting for a machine when a period ended (014 research R13). Every
//! run waits for some minutes, so only the end of the period says something.

use super::attribution::{Attributed, attribute};
use super::scope::group;
use super::{Inputs, Period};
use crate::models::MachineKind;

/// A sold wash or dry, from when it was sold until it was put in a machine or said not to be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaitIn {
    pub kind: MachineKind,
    pub sold_ms: i64,
    pub until_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Waiting {
    pub washes: i64,
    pub dries: i64,
}

impl Waiting {
    pub fn of(self, kind: MachineKind) -> i64 {
        match kind {
            MachineKind::Washer => self.washes,
            MachineKind::Dryer => self.dries,
        }
    }

    pub fn at_end(inputs: &Inputs, period: &Period, grace_ms: i64, now_ms: i64) -> Self {
        let group = group(inputs, period);
        let shifts = inputs.shifts.iter().filter(|s| group.contains(&s.id));
        let closes = shifts.map(|s| s.closed_ms.unwrap_or(now_ms));
        let days = match *period {
            Period::Days {
                to_ms,
                attendant: None,
                ..
            } => Some(to_ms.unwrap_or(now_ms)),
            _ => None,
        };
        let Some(end) = closes.chain(days).max().map(|end| end.min(now_ms)) else {
            return Self::default();
        };
        // Put in within the grace time, it counts in the shift that closed.
        let settled = |ms: i64| {
            ms <= end
                || matches!(attribute(ms, &inputs.shifts, grace_ms),
                    Attributed::Shift { id, .. } if group.contains(&id))
        };
        let left = |kind| {
            let waits = inputs.waits.iter().filter(|w| w.kind == kind);
            waits
                .filter(|w| w.sold_ms <= end && !w.until_ms.is_some_and(settled))
                .count() as i64
        };
        Self {
            washes: left(MachineKind::Washer),
            dries: left(MachineKind::Dryer),
        }
    }
}
