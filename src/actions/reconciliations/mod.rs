//! Sales against counted cycles (004), derived whenever a page asks; nothing is stored (R1).
//! Counts only: no sale is paired with a cycle, no mode is named and no duration is used (R2).
//! Everything here is pure, so the generated suite (SC-001) runs it with no database.

pub mod attribution;
pub mod counts;
mod reconcile;
mod scope;
pub mod stretches;
pub mod timeline;
pub mod verdict;
mod waiting;

use std::collections::BTreeMap;

use laravel::str::Uuid;
use serde::Serialize;

pub use reconcile::reconcile;
pub use waiting::{WaitIn, Waiting};

use crate::models::{CycleStatus, EventKind, GapCause, IncompleteReason, MachineKind, SaleState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShiftIn {
    pub id: Uuid,
    pub opened_by: Uuid,
    pub opened_ms: i64,
    pub closed_ms: Option<i64>,
}

/// A sold wash or dry that was put in a machine, with its sale's state (003 `VoidHistory`). It goes
/// by the time it was first put in, as a cycle does (014 research R13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunIn {
    pub order_id: Uuid,
    pub number: i64,
    pub machine_id: Uuid,
    pub ts_ms: i64,
    pub put_in_by: Uuid,
    pub item_name: String,
    pub state: SaleState,
    pub approved_ms: Option<i64>,
    /// Its sale is not paid yet.
    pub owed: bool,
}

/// A sold wash or dry that was given up, at the time somebody said so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotDoneIn {
    pub order_id: Uuid,
    pub number: i64,
    pub kind: MachineKind,
    pub reason: String,
    pub by: Uuid,
    pub ts_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CycleIn {
    pub machine_id: Uuid,
    pub channel_id: Uuid,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    pub status: CycleStatus,
    pub incomplete_reason: Option<IncompleteReason>,
    pub spans_gap: bool,
    pub boundary_uncertain: bool,
    pub profile_not_validated: bool,
}

/// Unrecognised activity: noted, never counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpanIn {
    pub machine_id: Uuid,
    pub started_ms: i64,
    pub ended_ms: i64,
}

/// A `gap`, `relay_off`, `meter_disabled` or `meter_enabled` event of a meter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventIn {
    pub meter_id: Uuid,
    /// The one channel it is of; none is the whole meter.
    pub channel_id: Option<Uuid>,
    pub kind: EventKind,
    pub cause: Option<GapCause>,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FittingIn {
    pub machine_id: Uuid,
    pub meter_id: Uuid,
    pub channel_id: Uuid,
    pub from_ms: i64,
    pub to_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MachineIn {
    pub id: Uuid,
    pub name: String,
    pub kind: MachineKind,
    pub active: bool,
    #[serde(skip)]
    pub validated: bool,
}

impl EventIn {
    /// Whether it is of what `on` measured: its channel, or its whole meter.
    pub fn is_of(&self, on: &FittingIn) -> bool {
        self.meter_id == on.meter_id && self.channel_id.is_none_or(|c| c == on.channel_id)
    }
}

/// Every stored row a reconciliation reads (data-model.md "What is read"). `shifts` also holds
/// the shifts just before and after the period, so the grace window ends where the next opens.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    pub shifts: Vec<ShiftIn>,
    pub runs: Vec<RunIn>,
    pub waits: Vec<WaitIn>,
    pub not_done: Vec<NotDoneIn>,
    pub cycles: Vec<CycleIn>,
    pub unrecognised: Vec<SpanIn>,
    pub events: Vec<EventIn>,
    pub assignments: Vec<FittingIn>,
    pub machines: Vec<MachineIn>,
}

/// One shift, or the shifts opened in a range of shop-local days already turned into epoch ms
/// (either end open), optionally one attendant's (R4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Shift(Uuid),
    Days {
        from_ms: Option<i64>,
        to_ms: Option<i64>,
        attendant: Option<Uuid>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    NotMetered,
    NotValidated,
    MoreCounted,
    CannotCheck,
    MoreSold,
    Uncertain,
    Matches,
}

impl Verdict {
    pub const ALL: [Self; 7] = [
        Self::NotMetered,
        Self::NotValidated,
        Self::MoreCounted,
        Self::CannotCheck,
        Self::MoreSold,
        Self::Uncertain,
        Self::Matches,
    ];

    pub fn is_disagreement(self) -> bool {
        matches!(self, Self::MoreCounted | Self::MoreSold)
    }
}

/// Why the meter could not see the machine (data-model.md `UnknownStretch.cause`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    MeterUnreachable,
    MeterError,
    AuthFailed,
    MeterRestarted,
    RelayOff,
    MeterDisabled,
    NoMeter,
    ServerStopped,
    ServerOffline,
    RouterUnreachable,
}

impl From<GapCause> for Cause {
    fn from(c: GapCause) -> Self {
        match c {
            GapCause::ServerStopped => Self::ServerStopped,
            GapCause::ServerOffline => Self::ServerOffline,
            GapCause::RouterUnreachable => Self::RouterUnreachable,
            GapCause::MeterUnreachable => Self::MeterUnreachable,
            GapCause::MeterError => Self::MeterError,
            GapCause::AuthFailed => Self::AuthFailed,
            GapCause::MeterRestarted => Self::MeterRestarted,
        }
    }
}

/// A stretch the meter could not see, clipped to the period; `open` while it is still going.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Stretch {
    pub from_ms: i64,
    pub to_ms: i64,
    pub open: bool,
    pub cause: Cause,
    pub shop_wide: bool,
}

/// One machine's sold against counted (data-model.md `MachineRow`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineRow {
    pub machine: MachineIn,
    pub sold: i64,
    pub voided: i64,
    pub voided_after_close: bool,
    pub pending: i64,
    /// Those of `sold` that are not paid yet.
    pub owed: i64,
    pub counted: i64,
    pub counted_low: i64,
    pub at_least: bool,
    pub uncertain_cycles: i64,
    pub in_grace: i64,
    pub unrecognised_ms: Vec<i64>,
    pub stretches: Vec<Stretch>,
    /// Time the meter could not see, machine and shop-wide stretches together, overlaps once.
    pub unknown_ms: i64,
    pub verdict: Verdict,
    pub by: Option<i64>,
    /// More was counted than sold while a load for such a machine still waited (014 R13).
    pub maybe_unmarked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub sold: i64,
    pub counted: i64,
    pub at_least: bool,
    pub by_verdict: BTreeMap<Verdict, i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reconciliation {
    pub rows: Vec<MachineRow>,
    pub shop_stretches: Vec<Stretch>,
    /// What no shift owns, decided on its own (011 R5): only the machines with something in it.
    pub no_shift: Vec<MachineRow>,
    pub totals: Totals,
    pub waiting: Waiting,
    /// First given up first.
    pub not_done: Vec<NotDoneIn>,
    /// A chosen shift is still open, so the numbers will change.
    pub open: bool,
    /// Shifts the period did not choose, counted with it because they were open at the same time.
    pub together: Vec<Uuid>,
}
