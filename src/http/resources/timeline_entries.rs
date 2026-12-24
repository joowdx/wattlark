//! One machine's timeline entries as `Reconciliation/Machine` shows them (004 US4). Each entry
//! stands alone: no ids that would pair a sale with a cycle, and no mode or programme.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::{StretchResource, labels};
use crate::actions::reconciliations::CycleIn;
use crate::actions::reconciliations::timeline::{Entry, Listed};
use crate::models::{CycleStatus, IncompleteReason, SaleState};

#[derive(Clone, Debug, Serialize)]
pub struct TimelineEntryResource {
    #[serde(flatten)]
    entry: EntryResource,
    /// Sent only when no shift owns the entry (011 R5).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    no_shift: bool,
}

impl TimelineEntryResource {
    /// `names` maps whoever recorded a sale to their username.
    pub fn new(listed: &Listed, names: &HashMap<Uuid, String>) -> Self {
        Self {
            entry: EntryResource::new(&listed.entry, names),
            no_shift: listed.no_shift,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EntryResource {
    Stretch {
        stretch: StretchResource,
    },
    Sale {
        ts_ms: i64,
        attendant: String,
        item: String,
        quantity: i64,
        state: SaleState,
        state_label: &'static str,
    },
    Cycle {
        started_ms: i64,
        ended_ms: Option<i64>,
        status: CycleStatus,
        flags: Vec<&'static str>,
        flags_label: Option<String>,
        in_grace: bool,
    },
    Unrecognised {
        started_ms: i64,
        ended_ms: i64,
    },
}

impl EntryResource {
    fn new(entry: &Entry, names: &HashMap<Uuid, String>) -> Self {
        match entry {
            Entry::Stretch(s) => Self::Stretch {
                stretch: StretchResource::from(s),
            },
            Entry::Sale {
                ts_ms,
                recorded_by,
                item,
                quantity,
                state,
            } => Self::Sale {
                ts_ms: *ts_ms,
                attendant: names.get(recorded_by).cloned().unwrap_or_default(),
                item: item.clone(),
                quantity: *quantity,
                state: *state,
                state_label: labels::sale_state(*state),
            },
            Entry::Cycle { cycle, in_grace } => {
                let flags = flags(cycle);
                let mut label = labels::cycle_flags(&flags);
                if *in_grace {
                    label = Some(match label {
                        Some(l) => format!("{l}; {}", labels::IN_GRACE),
                        None => labels::IN_GRACE.to_owned(),
                    });
                }
                Self::Cycle {
                    started_ms: cycle.started_ms,
                    ended_ms: cycle.ended_ms,
                    status: cycle.status,
                    flags,
                    flags_label: label,
                    in_grace: *in_grace,
                }
            }
            Entry::Unrecognised {
                started_ms,
                ended_ms,
            } => Self::Unrecognised {
                started_ms: *started_ms,
                ended_ms: *ended_ms,
            },
        }
    }
}

fn flags(c: &CycleIn) -> Vec<&'static str> {
    let reason = c.incomplete_reason.map(|r| match r {
        IncompleteReason::StartInGap => "start_in_gap",
        IncompleteReason::EndInGap => "end_in_gap",
        IncompleteReason::StoppedMidway => "stopped_midway",
        IncompleteReason::PlugChanged => "plug_changed",
    });
    reason
        .into_iter()
        .chain(c.spans_gap.then_some("spans_gap"))
        .chain(c.boundary_uncertain.then_some("boundary_uncertain"))
        .chain(c.profile_not_validated.then_some("profile_not_validated"))
        .collect()
}
