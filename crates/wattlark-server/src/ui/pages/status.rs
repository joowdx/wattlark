//! The shop's status page: one row per machine with its plug's latest reading and state
//! (005 US1 AS1-8; live updates in US2).

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;

use super::{Account, Ctx, Layout, fail, local_time, render};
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

/// A registered plug on no machine.
#[derive(Deserialize)]
pub struct LooseEntry {
    pub device_id: i64,
    pub mac: String,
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
    #[serde(default)]
    pub unassigned: Vec<LooseEntry>,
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
    /// The last reading is older than the shop's gap threshold.
    pub stale: bool,
    /// Not answering: it may have a new address the server cannot find (another subnet).
    pub scan_hint: bool,
}

/// What both kinds of row share.
struct Parts {
    machine_id: i64,
    name: String,
    kind: &'static str,
    device_id: i64,
    ip: Option<String>,
    state: String,
    gap_cause: Option<String>,
    since_ms: i64,
    last_reading: Option<Reading>,
}

/// Render-time facts: server time, shop zone and gap threshold.
pub struct View<'a> {
    pub now_ms: i64,
    pub zone: &'a str,
    pub threshold_ms: i64,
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
    pub fn machine(e: StatusEntry, v: &View) -> Self {
        Self::build(
            Parts {
                machine_id: e.machine_id,
                name: e.machine_name,
                kind: labels::machine_kind(&e.kind),
                device_id: e.device_id.unwrap_or(0),
                ip: e.ip,
                state: e.state,
                gap_cause: e.gap_cause,
                since_ms: e.since_ms,
                last_reading: e.last_reading,
            },
            v,
        )
    }

    pub fn loose(e: LooseEntry, v: &View) -> Self {
        Self::build(
            Parts {
                machine_id: 0,
                name: e.mac,
                kind: "",
                device_id: e.device_id,
                ip: e.ip,
                state: e.state,
                gap_cause: e.gap_cause,
                since_ms: e.since_ms,
                last_reading: e.last_reading,
            },
            v,
        )
    }

    fn build(p: Parts, v: &View) -> Self {
        let r = p.last_reading.as_ref();
        let ts = r.map_or(0, |r| r.ts_ms);
        Self {
            machine_id: p.machine_id,
            name: p.name,
            kind: p.kind,
            device_id: p.device_id,
            ip: p.ip.unwrap_or_default(),
            state: labels::state(&p.state),
            cause: p
                .gap_cause
                .as_deref()
                .map(labels::cause_code)
                .unwrap_or_default(),
            since: local_time(p.since_ms, v.zone),
            scan_hint: p.state == "gap" && p.gap_cause.as_deref() == Some("plug_unreachable"),
            state_code: p.state,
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
            ts,
            age: r.map(|r| age(v.now_ms, r.ts_ms)).unwrap_or_default(),
            stale: r.is_some() && v.now_ms - ts > v.threshold_ms,
        }
    }
}

/// An account whose password the plugs refused (AS2-5).
pub struct Refused {
    pub id: i64,
    pub login: String,
}

#[derive(Template)]
#[template(path = "status.html")]
pub struct StatusPage {
    pub l: Layout,
    pub rows: Vec<StatusRow>,
    pub unassigned: Vec<StatusRow>,
    pub refused: Vec<Refused>,
    pub now_ms: i64,
    pub threshold_ms: i64,
    pub labels: String,
}

pub async fn page(ctx: Ctx, Path(shop): Path<i64>) -> Response {
    let (l, s) = match Layout::build(&ctx, "Status", Some(shop), "status").await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let (zone, threshold_s) = s.map_or((String::new(), 10), |s| (s.time_zone, s.gap_threshold_s));
    let st: StatusOut = match ctx.api.get(&format!("/api/shops/{shop}/status")).await {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let accounts: Vec<Account> = match ctx.api.get(&format!("/api/shops/{shop}/accounts")).await {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let v = View {
        now_ms: st.generated_ms,
        zone: &zone,
        threshold_ms: threshold_s * 1000,
    };
    let rows = st
        .machines
        .into_iter()
        .map(|e| StatusRow::machine(e, &v))
        .collect();
    let unassigned = st
        .unassigned
        .into_iter()
        .map(|e| StatusRow::loose(e, &v))
        .collect();
    let refused = accounts
        .into_iter()
        .filter(|a| a.status == "needs_password")
        .map(|a| Refused {
            id: a.id,
            login: a.login,
        })
        .collect();
    let page = StatusPage {
        l,
        rows,
        unassigned,
        refused,
        now_ms: v.now_ms,
        threshold_ms: v.threshold_ms,
        labels: labels::js_labels(),
    };
    render(StatusCode::OK, &page)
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
