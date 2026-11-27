//! Plain words for every code the screens show (005 research R9, FR-011). The enum matches are
//! exhaustive, so a new event kind or gap cause does not compile until it has a label.

use serde_json::json;
use wattlark_core::witness::{EventKind, GapCause};

/// A device or machine state from the status API.
pub fn state(s: &str) -> &'static str {
    match s {
        "recording" => "Recording",
        "gap" => "Not recording",
        "relay_off" => "Relay switched off",
        "disabled" => "Disabled",
        "unassigned" => "No plug",
        _ => "Unknown state",
    }
}

pub const STATES: [&str; 5] = ["recording", "gap", "relay_off", "disabled", "unassigned"];

pub fn kind(k: EventKind) -> &'static str {
    match k {
        EventKind::Gap => "Not recording",
        EventKind::RelayOff => "Relay switched off",
        EventKind::PlugRestarted => "Plug restarted",
        EventKind::AddressChanged => "Plug address changed",
        EventKind::WrongDevice => "A different plug answered",
        EventKind::DeviceDisabled => "Plug disabled",
        EventKind::DeviceEnabled => "Plug enabled",
        EventKind::ClockAdjusted => "Server clock adjusted",
        EventKind::StorageLow => "Storage low",
    }
}

pub fn cause(c: GapCause) -> &'static str {
    match c {
        GapCause::ServerStopped => "Server was stopped",
        GapCause::ServerOffline => "Server lost its network",
        GapCause::RouterUnreachable => "Server cannot reach the router",
        GapCause::PlugUnreachable => "Plug not answering on the network",
        GapCause::PlugError => "Plug answered with an error",
        GapCause::AuthFailed => "Plug refused the account password",
        GapCause::PlugRestarted => "Plug restarted",
    }
}

/// An event kind code from the API; an unknown code still reads as words.
pub fn kind_code(code: &str) -> String {
    EventKind::parse(code).map_or_else(|| format!("Other event ({code})"), |k| kind(k).into())
}

/// A gap cause code from the API.
pub fn cause_code(code: &str) -> String {
    GapCause::parse(code).map_or_else(|| format!("Other cause ({code})"), |c| cause(c).into())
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

/// What a change-history entry is about (data-model.md audit_log `entity`).
pub fn audit_entity(e: &str) -> &'static str {
    match e {
        "shop" => "Shop",
        "machine" => "Machine",
        "account" => "Account",
        "device" => "Plug",
        "assignment" => "Plug on machine",
        "user" => "Owner",
        _ => "Item",
    }
}

/// What happened to it (data-model.md audit_log `action`).
pub fn audit_action(a: &str) -> &'static str {
    match a {
        "create" => "added",
        "update" => "changed",
        "enable" => "enabled",
        "disable" => "disabled",
        "set_password" => "password re-entered",
        "assign" => "put on",
        "unassign" => "taken off",
        "status_change" => "status changed",
        "address_change" => "address changed",
        _ => "changed",
    }
}

/// Every error code the API returns (contracts/http-api.md).
pub const ERROR_CODES: [&str; 18] = [
    "already_set_up",
    "audit_broken",
    "bad_credentials",
    "device_assigned_elsewhere",
    "internal",
    "invalid",
    "login_taken",
    "mac_taken",
    "method_not_allowed",
    "name_taken",
    "not_found",
    "not_local",
    "password_refused",
    "rate_limited",
    "scan_failed",
    "scan_running",
    "unauthenticated",
    "unsupported_driver",
];

/// The sentence shown for a refused action.
pub fn error(code: &str) -> &'static str {
    match code {
        "already_set_up" => "The owner is already set up. Sign in instead.",
        "audit_broken" => {
            "Changes are refused: the change history failed verification. See the system page."
        }
        "bad_credentials" => "Sign-in failed. Check the login and password.",
        "device_assigned_elsewhere" => "This plug is assigned to another machine.",
        "internal" => "Something went wrong on the server.",
        "invalid" => "Some values are not valid. See the marked fields.",
        "login_taken" => "An account with this login already exists in this shop.",
        "mac_taken" => "A plug with this MAC address is already registered.",
        "method_not_allowed" => "That action is not allowed.",
        "name_taken" => "That name is already used.",
        "not_found" => "That item does not exist.",
        "not_local" => "Setup must be done on the server machine.",
        "password_refused" => "The plugs refused this account's password.",
        "rate_limited" => "Too many attempts — wait a minute and try again.",
        "scan_failed" => "The scan failed.",
        "scan_running" => "A scan is already running for this shop. Wait for it to finish.",
        "unauthenticated" => "Sign in first.",
        "unsupported_driver" => "That plug type is not supported.",
        _ => "The server refused the action.",
    }
}

/// State and cause words for `ui.js`, so the live view uses the same labels.
pub fn js_labels() -> String {
    let states: serde_json::Map<_, _> = STATES
        .iter()
        .map(|s| (s.to_string(), json!(state(s))))
        .collect();
    let causes: serde_json::Map<_, _> = GapCause::ALL
        .iter()
        .map(|c| (c.as_str().to_string(), json!(cause(*c))))
        .collect();
    json!({ "states": states, "causes": causes }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_has_a_label() {
        for s in STATES {
            assert_ne!(state(s), "Unknown state", "{s}");
        }
        for k in EventKind::ALL {
            assert!(!kind(k).is_empty());
            assert_eq!(kind_code(k.as_str()), kind(k));
        }
        for c in GapCause::ALL {
            assert!(!cause(c).is_empty());
            assert_eq!(cause_code(c.as_str()), cause(c));
        }
        for code in ERROR_CODES {
            assert_ne!(error(code), error("no_such_code"), "{code}");
        }
        assert!(!account_status("needs_password").is_empty());
    }

    #[test]
    fn unknown_codes_still_read_as_words() {
        assert!(kind_code("new_kind").starts_with("Other event"));
        assert!(cause_code("new_cause").starts_with("Other cause"));
    }

    #[test]
    fn js_labels_cover_states_and_causes() {
        let v: serde_json::Value = serde_json::from_str(&js_labels()).unwrap();
        assert_eq!(v["states"]["gap"], "Not recording");
        assert_eq!(
            v["causes"]["plug_unreachable"],
            "Plug not answering on the network"
        );
    }
}
