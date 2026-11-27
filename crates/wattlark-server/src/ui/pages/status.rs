//! The shop's status page: one row per machine with its plug's latest reading and state
//! (005 US1 AS1-8; live updates in US2).

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;

use super::{Ctx, Layout, fail, local_time, render};
use crate::ui::labels;

#[derive(Deserialize)]
pub struct Reading {
    pub ts_ms: i64,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    pub relay_on: bool,
}

#[derive(Deserialize)]
pub struct StatusEntry {
    pub machine_id: i64,
    pub machine_name: String,
    pub kind: String,
    pub device_id: Option<i64>,
    pub ip: Option<String>,
    pub state: String,
    pub gap_cause: Option<String>,
    pub since_ms: i64,
    pub last_reading: Option<Reading>,
}

#[derive(Deserialize)]
pub struct StatusOut {
    pub generated_ms: i64,
    pub machines: Vec<StatusEntry>,
}

/// One machine on the status page (data-model.md `StatusRow`).
pub struct StatusRow {
    pub machine_id: i64,
    pub name: String,
    pub kind: &'static str,
    /// 0 when the machine has no plug.
    pub device_id: i64,
    pub ip: String,
    pub state_code: String,
    pub state: &'static str,
    pub cause: String,
    pub since: String,
    pub power: String,
    pub voltage: String,
    pub current: String,
    pub relay: &'static str,
    /// Last reading time in ms, or 0.
    pub ts: i64,
    pub age: String,
}

pub fn power(w: f64) -> String {
    format!("{w:.1} W")
}

pub fn age(now_ms: i64, ts_ms: i64) -> String {
    let s = (now_ms - ts_ms).max(0) / 1000;
    match s {
        0..=59 => format!("{s} s ago"),
        60..=3599 => format!("{} min ago", s / 60),
        _ => format!("{} h ago", s / 3600),
    }
}

impl StatusRow {
    pub fn from(e: StatusEntry, now_ms: i64, zone: &str) -> Self {
        let r = e.last_reading.as_ref();
        Self {
            machine_id: e.machine_id,
            name: e.machine_name,
            kind: labels::machine_kind(&e.kind),
            device_id: e.device_id.unwrap_or(0),
            ip: e.ip.unwrap_or_default(),
            state: labels::state(&e.state),
            cause: e
                .gap_cause
                .as_deref()
                .map(labels::cause_code)
                .unwrap_or_default(),
            since: local_time(e.since_ms, zone),
            state_code: e.state,
            power: r.map(|r| power(r.power_w)).unwrap_or_default(),
            voltage: r
                .and_then(|r| r.voltage_v)
                .map(|v| format!("{v:.1} V"))
                .unwrap_or_default(),
            current: r
                .and_then(|r| r.current_a)
                .map(|a| format!("{a:.2} A"))
                .unwrap_or_default(),
            relay: match r {
                Some(r) if r.relay_on => "On",
                Some(_) => "Off",
                None => "",
            },
            ts: r.map_or(0, |r| r.ts_ms),
            age: r.map(|r| age(now_ms, r.ts_ms)).unwrap_or_default(),
        }
    }
}

#[derive(Template)]
#[template(path = "status.html")]
pub struct StatusPage {
    pub l: Layout,
    pub rows: Vec<StatusRow>,
}

pub async fn page(ctx: Ctx, Path(shop): Path<i64>) -> Response {
    let (l, s) = match Layout::build(&ctx, "Status", Some(shop), "status").await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let zone = s.map(|s| s.time_zone).unwrap_or_default();
    let st: StatusOut = match ctx.api.get(&format!("/api/shops/{shop}/status")).await {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let rows = st
        .machines
        .into_iter()
        .map(|e| StatusRow::from(e, st.generated_ms, &zone))
        .collect();
    render(StatusCode::OK, &StatusPage { l, rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readings_read_as_units() {
        assert_eq!(power(2.0), "2.0 W");
        assert_eq!(power(1234.56), "1234.6 W");
        assert_eq!(age(10_000, 7_400), "2 s ago");
        assert_eq!(age(200_000, 0), "3 min ago");
        assert_eq!(age(0, 5_000), "0 s ago");
    }
}
