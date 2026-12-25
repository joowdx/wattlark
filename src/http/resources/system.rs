//! The System page's storage card and the result of the change-history check (005 US5).

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::ChainStatus;
use crate::services::storage::Storage;

/// Past this the estimate says nothing useful in days.
const TEN_YEARS: f64 = 3650.0;

#[derive(Debug, Serialize)]
pub struct StorageSummary {
    pub free: String,
    pub per_day: String,
    pub days_left: String,
    pub low: bool,
}

impl From<Storage> for StorageSummary {
    fn from(s: Storage) -> Self {
        Self {
            free: s.free_bytes.map_or("Cannot be read".into(), bytes),
            per_day: match s.bytes_per_day {
                0 => "Not measured yet".into(),
                n => format!("{} a day", bytes(n)),
            },
            days_left: match s.days_left {
                None => "Not known yet".into(),
                Some(d) if d > TEN_YEARS => "More than 10 years".into(),
                Some(d) => format!("About {} days", d.floor().max(0.0) as i64),
            },
            low: s.low,
        }
    }
}

/// The flashed result of checking the chain again.
#[derive(Debug, Serialize)]
pub struct VerifyResult {
    pub ok: bool,
    pub entries: Option<u64>,
    pub first_bad_id: Option<Uuid>,
    pub unrecorded: Option<Unrecorded>,
}

/// A stored record that has no history entry, named in plain words ("sale line").
#[derive(Debug, Serialize)]
pub struct Unrecorded {
    pub what: &'static str,
    pub id: Uuid,
}

impl From<ChainStatus> for VerifyResult {
    fn from(status: ChainStatus) -> Self {
        match status {
            ChainStatus::Intact { entries } => Self {
                ok: true,
                entries: Some(entries),
                first_bad_id: None,
                unrecorded: None,
            },
            ChainStatus::Broken { first_bad_id } => Self {
                ok: false,
                entries: None,
                first_bad_id: Some(first_bad_id),
                unrecorded: None,
            },
            ChainStatus::Unrecorded { entity, id } => Self {
                ok: false,
                entries: None,
                first_bad_id: None,
                unrecorded: Some(Unrecorded {
                    what: match entity {
                        "sales" => "sale",
                        "sale_lines" => "sale line",
                        "shifts" => "shift",
                        "item_prices" => "price",
                        "package_parts" => "package part",
                        "sale_line_parts" => "sale line part",
                        "void_requests" => "void request",
                        "void_decisions" => "void decision",
                        other => other,
                    },
                    id,
                }),
            },
        }
    }
}

/// Units of 1000 with one decimal; plain bytes below 1 KB.
fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut unit = 0;
    while v >= 1000.0 && unit < UNITS.len() - 1 {
        v /= 1000.0;
        unit += 1;
    }
    match unit {
        0 => format!("{n} B"),
        _ => format!("{v:.1} {}", UNITS[unit]),
    }
}
