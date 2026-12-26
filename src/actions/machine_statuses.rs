//! One plain status per machine (009 FR-001), derived from what the server already records. It
//! is never stored: the pages and the live feed derive it again whenever they show it.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use crate::actions::meter_states::{self, MeterState, StatusState};
use crate::models::{Cycle, CycleStatus, GapCause, IncompleteReason, Machine, ServerRun};
use crate::services::ChannelLive;

/// How long a machine says Finished after its cycle ended (009 R4).
pub const FINISHED_FOR_MS: i64 = 15 * 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusCode {
    NoMeter,
    Disabled,
    NoReading,
    Connecting,
    Offline,
    SwitchedOff,
    Running,
    Finished,
    Idle,
}

/// The cycle a status speaks of, with the notes the owner already reads on a cycle.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CycleNote {
    pub status: CycleStatus,
    pub incomplete_reason: Option<IncompleteReason>,
    pub spans_gap: bool,
    pub boundary_uncertain: bool,
    pub profile_not_validated: bool,
    #[serde(skip)]
    pub started_ms: i64,
    #[serde(skip)]
    pub ended_ms: Option<i64>,
}

impl From<&Cycle> for CycleNote {
    fn from(c: &Cycle) -> Self {
        Self {
            status: c.status,
            incomplete_reason: c.incomplete_reason,
            spans_gap: c.spans_gap,
            boundary_uncertain: c.boundary_uncertain,
            profile_not_validated: c.profile_not_validated,
            started_ms: c.started_ms,
            ended_ms: c.ended_ms,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NextStep {
    pub href: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MachineStatus {
    pub code: StatusCode,
    pub since_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<GapCause>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycle: Option<CycleNote>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<NextStep>,
}

impl MachineStatus {
    /// What decides whether a live client must hear of a change (contract: status key).
    pub fn key(&self) -> (StatusCode, i64, Option<GapCause>) {
        (self.code, self.since_ms, self.cause)
    }

    /// Adds what the owner can do about an Offline meter (contract `next` by cause).
    pub fn with_next(mut self, shop: Uuid, meter: Uuid) -> Self {
        if let (StatusCode::Offline, Some(cause)) = (self.code, self.cause) {
            self.next = next_step(cause, shop, meter);
        }
        self
    }
}

/// Everything the status depends on, gathered by a page or by the live feed.
#[derive(Clone, Copy, Debug)]
pub struct StatusInputs {
    /// The meter-level state (001), with when it began.
    pub state: StatusState,
    pub gap_cause: Option<GapCause>,
    pub since_ms: i64,
    pub last_reading_ms: Option<i64>,
    /// When this server run started; a reading from before it says nothing about now.
    pub run_start_ms: Option<i64>,
    pub open_cycle: Option<CycleNote>,
    pub last_ended: Option<CycleNote>,
}

/// The cycles of a shop's machines and this run's start, read at once: what a meter's state leaves
/// out of a status.
pub struct StoredCycles {
    run_start_ms: Option<i64>,
    open: HashMap<Uuid, CycleNote>,
    last_ended: HashMap<Uuid, CycleNote>,
}

impl StoredCycles {
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let notes = |cycles: Vec<Cycle>| {
            let note = |c: &Cycle| (c.machine_id, CycleNote::from(c));
            cycles.iter().map(note).collect()
        };
        Ok(Self {
            run_start_ms: ServerRun::latest_start().await?,
            open: notes(Cycle::open_in(shop).await?),
            last_ended: notes(Cycle::last_ended_in(shop).await?),
        })
    }

    /// The machine's status as `on` tells it, with what the owner can do about its meter.
    pub fn status(
        &self,
        machine: &Machine,
        meter: Option<Uuid>,
        on: &MeterState,
        now_ms: i64,
    ) -> MachineStatus {
        let inputs = StatusInputs {
            state: on.state,
            gap_cause: on.gap_cause,
            since_ms: on.since_ms,
            last_reading_ms: on.last_reading.as_ref().map(|r| r.ts_ms),
            run_start_ms: self.run_start_ms,
            open_cycle: self.open.get(&machine.id).copied(),
            last_ended: self.last_ended.get(&machine.id).copied(),
        };
        let status = derive(&inputs, now_ms);
        match meter {
            Some(meter) => status.with_next(machine.shop_id, meter),
            None => status,
        }
    }
}

/// Whether the screens show `machine` as running now; not when its meter cannot tell (017 R1).
pub async fn is_running(
    machine: &Machine,
    live: &HashMap<Uuid, ChannelLive>,
    now_ms: i64,
) -> laravel::Result<bool> {
    let Some(meter) = meter_states::on_machine(machine, live, now_ms).await? else {
        return Ok(false);
    };
    let cycles = StoredCycles::of(machine.shop_id).await?;
    Ok(cycles.status(machine, None, &meter, now_ms).code == StatusCode::Running)
}

/// The status in the FR-001 order: the first that holds wins.
pub fn derive(i: &StatusInputs, now_ms: i64) -> MachineStatus {
    let status = |code, since_ms| MachineStatus {
        code,
        since_ms,
        cause: None,
        cycle: None,
        next: None,
    };
    let server_side = i.gap_cause.is_some_and(GapCause::is_server_side);
    let read_this_run = match (i.last_reading_ms, i.run_start_ms) {
        (Some(read), Some(run)) => read >= run,
        (Some(_), None) => true,
        (None, _) => false,
    };

    match i.state {
        StatusState::Unassigned => return status(StatusCode::NoMeter, i.since_ms),
        StatusState::Disabled => return status(StatusCode::Disabled, i.since_ms),
        StatusState::Gap if server_side => {
            return MachineStatus {
                cause: i.gap_cause,
                ..status(StatusCode::NoReading, i.since_ms)
            };
        }
        _ => {}
    }
    if i.state == StatusState::Recording && !read_this_run {
        return status(StatusCode::Connecting, i.run_start_ms.unwrap_or(i.since_ms));
    }
    match i.state {
        StatusState::Gap => {
            return MachineStatus {
                cause: i.gap_cause,
                cycle: i.open_cycle,
                ..status(StatusCode::Offline, i.since_ms)
            };
        }
        StatusState::RelayOff => return status(StatusCode::SwitchedOff, i.since_ms),
        _ => {}
    }
    if let Some(open) = i.open_cycle {
        return MachineStatus {
            cycle: Some(open),
            ..status(StatusCode::Running, open.started_ms)
        };
    }
    let ended = i.last_ended.and_then(|c| c.ended_ms.map(|e| (c, e)));
    match ended {
        Some((c, e)) if now_ms - e < FINISHED_FOR_MS => MachineStatus {
            cycle: Some(c),
            ..status(StatusCode::Finished, e)
        },
        Some((_, e)) => status(StatusCode::Idle, e.max(i.since_ms)),
        None => status(StatusCode::Idle, i.since_ms),
    }
}

/// Where the owner puts an Offline meter right (contract `next` by cause); the page has the words.
pub fn next_step(cause: GapCause, shop: Uuid, meter: Uuid) -> Option<NextStep> {
    let anchor = match cause {
        GapCause::MeterUnreachable | GapCause::MeterRestarted => "add".to_owned(),
        GapCause::AuthFailed => format!("password-{meter}"),
        _ => return None,
    };
    Some(NextStep {
        href: format!("/shops/{shop}/meters#{anchor}"),
    })
}
