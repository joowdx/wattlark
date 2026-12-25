//! The words the owner reads for codes (005 contracts/ui-pages.md). The screens get the shared
//! part as the `labels` prop so the live view uses the same words.

mod history;
mod reconciliation;

use std::collections::BTreeMap;

use serde::Serialize;

use crate::actions::machine_statuses::StatusCode;
use crate::actions::meter_states::StatusState;
use crate::models::{EventKind, GapCause, ServicePhotoState};

pub use history::{asks, audit_action, audit_entity, audit_field, said_of_running, shop_icon};
pub use reconciliation::{
    IN_GRACE, MAYBE_UNMARKED, counted, cycle_flags, sale_state, stretch_cause, verdict,
    verdict_causes,
};

const STATES: [&str; 5] = ["recording", "gap", "relay_off", "disabled", "unassigned"];
/// Machine status codes (009 FR-001), in precedence order.
const STATUSES: [StatusCode; 9] = [
    StatusCode::NoMeter,
    StatusCode::Disabled,
    StatusCode::NoReading,
    StatusCode::Connecting,
    StatusCode::Offline,
    StatusCode::SwitchedOff,
    StatusCode::Running,
    StatusCode::Finished,
    StatusCode::Idle,
];
const KINDS: [EventKind; 9] = [
    EventKind::Gap,
    EventKind::RelayOff,
    EventKind::MeterRestarted,
    EventKind::AddressChanged,
    EventKind::WrongMeter,
    EventKind::MeterDisabled,
    EventKind::MeterEnabled,
    EventKind::ClockAdjusted,
    EventKind::StorageLow,
];
const CAUSES: [GapCause; 7] = [
    GapCause::ServerStopped,
    GapCause::ServerOffline,
    GapCause::RouterUnreachable,
    GapCause::MeterUnreachable,
    GapCause::MeterError,
    GapCause::AuthFailed,
    GapCause::MeterRestarted,
];

const PHOTOS: [ServicePhotoState; 6] = [
    ServicePhotoState::Waiting,
    ServicePhotoState::Never,
    ServicePhotoState::Here,
    ServicePhotoState::Changed,
    ServicePhotoState::Missing,
    ServicePhotoState::Erased,
];

const CYCLE_WORDS: [&str; 10] = [
    "in_progress",
    "complete",
    "incomplete",
    "start_in_gap",
    "end_in_gap",
    "stopped_midway",
    "meter_changed",
    "spans_gap",
    "boundary_uncertain",
    "profile_not_validated",
];

/// The `labels` shared prop.
#[derive(Debug, Serialize)]
pub struct Labels {
    causes: BTreeMap<String, &'static str>,
    kinds: BTreeMap<String, &'static str>,
    states: BTreeMap<&'static str, &'static str>,
    account_status: BTreeMap<&'static str, &'static str>,
    machine_kinds: BTreeMap<&'static str, &'static str>,
    /// Cycle statuses, incomplete reasons and flags (spec 002 FR-016).
    cycles: BTreeMap<&'static str, &'static str>,
    /// A machine's one status (009).
    statuses: BTreeMap<String, &'static str>,
    /// What became of a photo taken for a service (021).
    photos: BTreeMap<String, &'static str>,
}

impl Labels {
    pub fn shared() -> Self {
        Self {
            causes: CAUSES.iter().map(|c| (code(c), cause(*c))).collect(),
            kinds: KINDS.iter().map(|k| (code(k), kind(*k))).collect(),
            states: STATES.iter().map(|s| (*s, state(s))).collect(),
            account_status: ["ok", "needs_password"]
                .into_iter()
                .map(|s| (s, account_status(s)))
                .collect(),
            machine_kinds: ["washer", "dryer"]
                .into_iter()
                .map(|k| (k, machine_kind(k)))
                .collect(),
            cycles: CYCLE_WORDS.iter().map(|w| (*w, cycle(w))).collect(),
            statuses: STATUSES.iter().map(|s| (code(s), status(*s))).collect(),
            photos: PHOTOS.iter().map(|p| (code(p), photo(*p))).collect(),
        }
    }
}

fn code(value: &impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

pub fn state(s: &str) -> &'static str {
    match s {
        "recording" => "Online",
        "gap" => "Offline",
        "relay_off" => "Switched off",
        "disabled" => "Disabled",
        "unassigned" => "No meter",
        _ => "Unknown state",
    }
}

pub fn status(s: StatusCode) -> &'static str {
    match s {
        StatusCode::Running => "Running",
        StatusCode::Finished => "Finished",
        StatusCode::Idle => "Idle",
        StatusCode::Offline => "Offline",
        StatusCode::NoReading => "No reading",
        StatusCode::Connecting => "Connecting",
        StatusCode::SwitchedOff => "Switched off",
        StatusCode::Disabled => "Disabled",
        StatusCode::NoMeter => "No meter",
    }
}

pub fn photo(state: ServicePhotoState) -> &'static str {
    match state {
        ServicePhotoState::Waiting => "Still on the tablet",
        ServicePhotoState::Never => "Never arrived",
        ServicePhotoState::Here => "The photo taken for this sale",
        ServicePhotoState::Changed => "This file was changed after it arrived",
        ServicePhotoState::Missing => "The file is missing on the server",
        ServicePhotoState::Erased => "Erased",
    }
}

pub fn kind(k: EventKind) -> &'static str {
    match k {
        EventKind::Gap => "Meter offline",
        EventKind::RelayOff => "Switched off",
        EventKind::MeterRestarted => "Meter restarted",
        EventKind::AddressChanged => "Meter address changed",
        EventKind::WrongMeter => "A different meter answered",
        EventKind::MeterDisabled => "Meter disabled",
        EventKind::MeterEnabled => "Meter enabled",
        EventKind::ClockAdjusted => "Server clock adjusted",
        EventKind::StorageLow => "Storage low",
    }
}

/// A meter-level state as the meters page words it: a gap with a server-side cause is no fault of
/// the meter (009 FR-007).
pub fn meter_state(state: StatusState, cause: Option<GapCause>) -> &'static str {
    match state {
        StatusState::Gap if cause.is_some_and(GapCause::is_server_side) => {
            status(StatusCode::NoReading)
        }
        StatusState::Recording => self::state("recording"),
        StatusState::Gap => self::state("gap"),
        StatusState::RelayOff => self::state("relay_off"),
        StatusState::Disabled => self::state("disabled"),
        StatusState::Unassigned => self::state("unassigned"),
    }
}

/// An event as the event list words it; a gap with a server-side cause reads No reading.
pub fn event(k: EventKind, cause: Option<GapCause>) -> &'static str {
    if k == EventKind::Gap && cause.is_some_and(GapCause::is_server_side) {
        return status(StatusCode::NoReading);
    }
    kind(k)
}

pub fn cause(c: GapCause) -> &'static str {
    match c {
        GapCause::ServerStopped => "Server was stopped",
        GapCause::ServerOffline => "Server lost its network",
        GapCause::RouterUnreachable => "Server cannot reach the router",
        GapCause::MeterUnreachable => "Meter not answering on the network",
        GapCause::MeterError => "Meter answered with an error",
        GapCause::AuthFailed => "Meter refused the account password",
        GapCause::MeterRestarted => "Meter restarted",
    }
}

/// A cycle status, incomplete reason or flag.
pub fn cycle(code: &str) -> &'static str {
    match code {
        "in_progress" => "In progress",
        "complete" => "Complete",
        "incomplete" => "Incomplete",
        "start_in_gap" => "Start not recorded (metering gap)",
        "end_in_gap" => "End not recorded (metering gap)",
        "stopped_midway" => "Stopped before the final spin",
        "meter_changed" => "Meter moved during the cycle",
        "spans_gap" => "Metering gap during the cycle",
        "boundary_uncertain" => "Boundary with the next cycle unclear",
        "profile_not_validated" => "General profile, not checked on this machine",
        _ => "Unknown",
    }
}

pub fn account_status(s: &str) -> &'static str {
    match s {
        "ok" => "OK",
        "needs_password" => "Password needs re-entry",
        _ => "Unknown",
    }
}

pub fn machine_kind(k: &str) -> &'static str {
    match k {
        "washer" => "Washer",
        "dryer" => "Dryer",
        _ => "Machine",
    }
}

pub fn vendor(v: &str) -> &'static str {
    match v {
        "tplink" => "TP-Link (Tapo)",
        _ => "Other vendor",
    }
}

/// The plain-word sentence for a refusal of a whole form or an error page.
pub fn error(code: &str) -> &'static str {
    match code {
        "already_set_up" => "The owner is already set up. Sign in instead.",
        "audit_broken" => {
            "Changes are refused: the change history failed verification. See the system page."
        }
        "bad_credentials" => "Sign-in failed. Check the username and password.",
        "meter_assigned_elsewhere" => "This meter is assigned to another machine.",
        "internal" => "Something went wrong on the server.",
        "invalid" => "Some values are not valid. See the marked fields.",
        "username_taken" => "An account with this username already exists in this shop.",
        "mac_taken" => "A meter with this MAC address is already registered.",
        "method_not_allowed" => "That action is not allowed.",
        "already_paid" => "Already paid.",
        "already_released" => "This order was already released.",
        "name_taken" => "That name is already used.",
        "not_found" => "That item does not exist.",
        "not_paid" => "This order is not paid.",
        "not_local" => "Setup must be done on the server machine.",
        "order_changed" => "This order was just changed.",
        "password_refused" => "The meters refused this account's password.",
        "rate_limited" => "Too many attempts — wait a minute and try again.",
        "runs_open" => "Say which machine each wash and dry was in, or that it was not done.",
        "scan_failed" => "The scan failed.",
        "scan_running" => "A scan is already running for this shop. Wait for it to finish.",
        "step_not_possible" => "This step does not fit the order any more.",
        "unauthenticated" => "Sign in first.",
        "unsupported_driver" => "That meter type is not supported.",
        "use_the_app" => "Use the Wattlark app on the shop's device.",
        "voided" => "The sale of this order was voided.",
        _ => "The server refused the action.",
    }
}
