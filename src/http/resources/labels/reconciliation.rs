//! The words of a reconciliation (004): verdicts with their possible causes, the counted figure,
//! why the meter could not see, cycle flags and sale states.

use crate::actions::reconciliations::{Cause, Verdict};
use crate::models::{GapCause, SaleState};

pub const IN_GRACE: &str = "Started after the close, counted in this shift";
pub const MAYBE_UNMARKED: &str = "A sold load may have been started without being marked.";

/// The verdict; `scope` is "this shift" or "these days", for the time the meter could not see.
pub fn verdict(v: Verdict, by: Option<i64>, unknown_ms: i64, scope: &str) -> String {
    let by = by.unwrap_or_default();
    match v {
        Verdict::NotMetered => "Not metered".to_owned(),
        Verdict::NotValidated => "Count not validated".to_owned(),
        Verdict::MoreCounted => format!("{by} more counted than sold"),
        Verdict::CannotCheck => format!(
            "Cannot be checked: the meter could not see {} of {scope}",
            span(unknown_ms)
        ),
        Verdict::MoreSold => format!("{by} more sold than counted"),
        Verdict::Uncertain => "Uncertain".to_owned(),
        Verdict::Matches => "Matches".to_owned(),
    }
}

/// What may explain the verdict; for "Not metered", whether no meter was fitted at all.
pub fn verdict_causes(v: Verdict, no_meter: bool) -> Option<String> {
    let words = match v {
        Verdict::MoreCounted => "a possible unpaid run",
        Verdict::MoreSold => "a machine fault, a customer who left, or a mistaken entry",
        Verdict::NotMetered if no_meter => "no meter fitted",
        Verdict::NotMetered => "meter disabled for the whole period",
        Verdict::NotValidated => "general profile, not checked on this machine",
        Verdict::Uncertain => "the sales fall inside the counted range",
        Verdict::CannotCheck | Verdict::Matches => return None,
    };
    Some(words.to_owned())
}

/// "3 counted", "at least 2 counted", "3 or 4 counted", "3 to 5 counted".
pub fn counted(high: i64, low: i64, at_least: bool) -> String {
    if at_least {
        format!("at least {low} counted")
    } else if low == high {
        format!("{high} counted")
    } else if low + 1 == high {
        format!("{low} or {high} counted")
    } else {
        format!("{low} to {high} counted")
    }
}

pub fn stretch_cause(c: Cause) -> &'static str {
    let gap = |g| super::cause(g);
    match c {
        Cause::MeterUnreachable => gap(GapCause::MeterUnreachable),
        Cause::MeterError => gap(GapCause::MeterError),
        Cause::AuthFailed => gap(GapCause::AuthFailed),
        Cause::MeterRestarted => gap(GapCause::MeterRestarted),
        Cause::ServerStopped => gap(GapCause::ServerStopped),
        Cause::ServerOffline => gap(GapCause::ServerOffline),
        Cause::RouterUnreachable => gap(GapCause::RouterUnreachable),
        Cause::RelayOff => "Meter switched off",
        Cause::MeterDisabled => "Meter disabled",
        Cause::NoMeter => "No meter fitted",
    }
}

/// A cycle's status and flag codes as one line, or `None` when it has none.
pub fn cycle_flags(codes: &[&str]) -> Option<String> {
    (!codes.is_empty()).then(|| {
        codes
            .iter()
            .map(|c| super::cycle(c))
            .collect::<Vec<_>>()
            .join("; ")
    })
}

pub fn sale_state(s: SaleState) -> &'static str {
    match s {
        SaleState::Recorded => "Recorded",
        SaleState::VoidPending => "Void pending",
        SaleState::Voided => "Voided",
        SaleState::VoidRejected => "Void rejected",
    }
}

/// `ms` to the nearest minute: "1 h", "1 h 20 min", "20 min", "under a minute".
fn span(ms: i64) -> String {
    let minutes = (ms + 30_000) / 60_000;
    match (minutes / 60, minutes % 60) {
        (0, 0) => "under a minute".to_owned(),
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}
